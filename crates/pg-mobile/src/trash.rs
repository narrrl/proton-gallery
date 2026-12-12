//! Deleting Proton media: it moves to the Proton trash, where it can be
//! restored here or from Proton's own apps, and leaves this app's catalog at
//! once. The trash view lists the photos volume's trash and, on an Axion
//! server with hidden albums, the trashed photos of hidden albums, which
//! Proton's trash listing leaves out.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TrashOutcome {
    pub trashed: u64,
    pub failed: u64,
}

/// One item of the Proton trash, for the trash view.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TrashedItem {
    /// The item's asset key, as the grid uses for thumbnails.
    pub asset_key: String,
    pub name: String,
    pub mime: String,
    /// When it was trashed, epoch seconds, if Proton said.
    pub trashed_at: Option<i64>,
    /// When the photo was taken, epoch seconds.
    pub captured_at: Option<i64>,
    /// It belongs to a hidden album; restoring puts it back there.
    pub hidden: bool,
}

impl GalleryEngine {
    async fn trash_keys(
        &self,
        account: &proton_gallery_drive_rs::auth::Account,
        asset_keys: &[String],
    ) -> Result<Vec<proton_sdk::ids::NodeUid>, GalleryError> {
        if asset_keys.len() > 5_000 {
            return Err(proton_gallery_rs::Error::Invalid("too many items at once".into()).into());
        }
        let mut uids = Vec::with_capacity(asset_keys.len());
        for key in asset_keys {
            let key: AssetKey = serde_json::from_str(key).map_err(|_| GalleryError::Operation {
                detail: "Invalid photo identity".into(),
            })?;
            if key.account != account.id {
                return Err(proton_gallery_rs::Error::NotFound.into());
            }
            uids.push(proton_gallery_drive_rs::node_uid(&key));
        }
        Ok(uids)
    }

    /// Run `restore` or `delete` over trashed items, 100 at a time.
    fn trash_action(
        &self,
        asset_keys: Vec<String>,
        restore: bool,
    ) -> Result<TrashOutcome, GalleryError> {
        self.runtime.block_on(async {
            let account = self.auth.account().await?;
            let uids = self.trash_keys(&account, &asset_keys).await?;
            let (mut done, mut failed) = (0, 0);
            for batch in uids.chunks(100) {
                let outcomes = if restore {
                    account.drive.restore_nodes(batch).await
                } else {
                    account.drive.delete_nodes(batch).await
                }
                .map_err(|e| {
                    tracing::warn!(
                        "trash action failed: {}",
                        proton_gallery_drive_rs::auth::cause_chain(&e)
                    );
                    GalleryError::Operation {
                        detail: "Couldn’t reach Proton. Check your connection and try again."
                            .into(),
                    }
                })?;
                for uid in batch {
                    match outcomes.iter().find(|(item, _)| item == uid) {
                        Some((_, Ok(()))) => done += 1,
                        _ => failed += 1,
                    }
                }
            }
            Ok(TrashOutcome {
                trashed: done,
                failed,
            })
        })
    }
}

#[uniffi::export]
impl GalleryEngine {
    /// What is in the Proton trash: trashed photos and videos, newest first.
    /// Related photos (a live photo's video) come with their main photo and
    /// are not listed apart.
    pub fn list_trash(&self) -> Result<Vec<TrashedItem>, GalleryError> {
        self.runtime.block_on(async {
            let account = self.auth.account().await?;
            let photos =
                proton_drive_rs::ProtonPhotosClient::from_drive_client(account.drive.clone());
            let failure = |e: proton_sdk::error::ProtonError| {
                tracing::warn!(
                    "listing the trash failed: {}",
                    proton_gallery_drive_rs::auth::cause_chain(&e)
                );
                GalleryError::Operation {
                    detail: "Couldn’t load the trash. Check your connection and try again.".into(),
                }
            };
            let mut items: Vec<(proton_drive_rs::TrashedNode, bool)> = photos
                .enumerate_trash()
                .await
                .map_err(failure)?
                .into_iter()
                .map(|n| (n, false))
                .collect();
            if let Some(root) = photos.get_photos_root().await.map_err(failure)? {
                let hidden = self
                    .app
                    .server_hidden_trash(&account, root.uid.volume_id.as_str())
                    .await
                    .unwrap_or_else(|e| {
                        tracing::warn!("listing hidden trash failed: {e}");
                        Vec::new()
                    });
                if !hidden.is_empty() {
                    let nodes = account
                        .drive
                        .enumerate_trashed_nodes_light(&hidden)
                        .await
                        .map_err(failure)?;
                    items.extend(nodes.into_iter().map(|n| (n, true)));
                }
            }
            let mut listed = Vec::with_capacity(items.len());
            for (trashed, hidden) in items {
                let node = trashed.node;
                let proton_drive_rs::NodeKind::File { media_type, .. } = &node.kind else {
                    continue;
                };
                if node
                    .photo
                    .as_ref()
                    .is_some_and(|p| p.main_photo_uid.is_some())
                {
                    continue;
                }
                let key = AssetKey {
                    account: account.id.clone(),
                    volume: proton_gallery_rs::model::VolumeId::new(node.uid.volume_id.as_str())?,
                    node: proton_gallery_rs::model::NodeId::new(node.uid.link_id.as_str())?,
                };
                listed.push(TrashedItem {
                    asset_key: serde_json::to_string(&key)
                        .map_err(proton_gallery_rs::Error::from)?,
                    name: node.name.clone(),
                    mime: media_type.clone(),
                    trashed_at: trashed.trash_time,
                    captured_at: node.photo.as_ref().map(|p| p.capture_time),
                    hidden,
                });
            }
            listed.sort_by_key(|item| std::cmp::Reverse(item.trashed_at));
            Ok(listed)
        })
    }

    /// Put trashed items back where they were; sync afterwards to see them.
    pub fn restore_trash(&self, asset_keys: Vec<String>) -> Result<TrashOutcome, GalleryError> {
        self.trash_action(asset_keys, true)
    }

    /// Delete trashed items for good.
    pub fn delete_trash(&self, asset_keys: Vec<String>) -> Result<TrashOutcome, GalleryError> {
        self.trash_action(asset_keys, false)
    }
}

#[uniffi::export]
impl GalleryEngine {
    /// Move Proton items (their `asset_key`s) to the Proton trash.
    pub fn trash_items(&self, asset_keys: Vec<String>) -> Result<TrashOutcome, GalleryError> {
        if asset_keys.len() > 5_000 {
            return Err(proton_gallery_rs::Error::Invalid(
                "too many items to delete at once".into(),
            )
            .into());
        }
        self.runtime.block_on(async {
            let account = self.auth.account().await?;
            let mut keys = Vec::with_capacity(asset_keys.len());
            for key in &asset_keys {
                let key: AssetKey = serde_json::from_str(key).map_err(|_| GalleryError::Operation {
                    detail: "Invalid photo identity".into(),
                })?;
                if key.account != account.id {
                    return Err(proton_gallery_rs::Error::NotFound.into());
                }
                keys.push(key);
            }
            let uids: Vec<_> = keys.iter().map(proton_gallery_drive_rs::node_uid).collect();
            let work = async {
                let mut trashed = Vec::new();
                let mut failed = 0;
                for (batch, uids) in keys.chunks(100).zip(uids.chunks(100)) {
                    let outcomes = account.drive.trash_nodes(uids).await.map_err(|e| {
                        tracing::warn!("trash failed: {}", proton_gallery_drive_rs::auth::cause_chain(&e));
                        GalleryError::Operation {
                            detail: "Couldn’t move to the Proton trash. Check your connection and try again.".into(),
                        }
                    })?;
                    for (key, uid) in batch.iter().zip(uids) {
                        match outcomes.iter().find(|(done, _)| done == uid) {
                            Some((_, Ok(()))) => trashed.push(key.clone()),
                            Some((_, Err(e))) => {
                                tracing::warn!("trash of one item failed: {}", proton_gallery_drive_rs::auth::cause_chain(e));
                                failed += 1;
                            }
                            None => failed += 1,
                        }
                    }
                }
                Ok::<_, GalleryError>((trashed, failed))
            };
            let (trashed, failed) = tokio::select! { biased;
                _ = account.cancel.cancelled() => return Err(proton_gallery_rs::Error::Cancelled.into()),
                result = work => result?,
            };
            let count = trashed.len() as u64;
            self.catalog.remove_assets(account.id.clone(), trashed).await?;
            Ok(TrashOutcome { trashed: count, failed })
        })
    }

    /// Photo picker identifiers removed after generation `after`, oldest
    /// first, with the generation to pass back for the next page.
    pub fn picker_deleted(
        &self,
        after: u64,
        limit: u32,
    ) -> Result<picker::PickerDeletions, GalleryError> {
        self.runtime.block_on(async {
            let Some(source) = self.picker_source().await? else {
                return Ok(picker::PickerDeletions {
                    ids: vec![],
                    next: None,
                });
            };
            let limit = limit.clamp(1, proton_gallery_rs::picker::PICKER_PAGE_MAX);
            let rows = self.catalog.picker_deletions(source, after, limit).await?;
            let next = (rows.len() == limit as usize)
                .then(|| rows.last().map(|(_, g)| *g))
                .flatten();
            Ok(picker::PickerDeletions {
                ids: rows.into_iter().map(|(node, _)| node.to_string()).collect(),
                next,
            })
        })
    }
}
