//! A view's outline for the grid, and favorites.
//!
//! The grid plans every row from the outline (identity, time and shape of each
//! item) and asks for the records of the rows it shows. The layout therefore
//! stays put while records load, and only a new outline, made after media was
//! added or removed, moves it.
use super::*;

/// Every item of a view in display order. Taken once; later changes to the
/// catalog need a new outline.
#[derive(uniffi::Object)]
pub struct ViewOutline(proton_gallery_app_rs::Outline);

#[uniffi::export]
impl ViewOutline {
    pub fn count(&self) -> u32 {
        self.0.len() as u32
    }

    /// Each item's [`GalleryItem::id`].
    pub fn ids(&self) -> Vec<String> {
        self.0.ids.clone()
    }

    /// Each item's [`GalleryItem::sort_time`].
    pub fn times(&self) -> Vec<i64> {
        self.0.times.clone()
    }

    /// Each item's width divided by its height, or 0 when not known yet.
    pub fn ratios(&self) -> Vec<f32> {
        self.0.ratios.clone()
    }
}

/// Which media of a view the grid shows. The default shows everything.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, uniffi::Record)]
pub struct OutlineFilter {
    pub kind: KindFilter,
    /// Only the Photos timeline mixes phone and Proton media; other views
    /// ignore it.
    pub storage: StorageFilter,
    pub favorites: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, uniffi::Enum)]
pub enum KindFilter {
    #[default]
    Any,
    Photos,
    Videos,
    Screenshots,
    Panoramas,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, uniffi::Enum)]
pub enum StorageFilter {
    #[default]
    Any,
    /// Phone media Proton holds no copy of yet.
    PhoneOnly,
    InProton,
}

impl From<OutlineFilter> for proton_gallery_app_rs::OutlineFilter {
    fn from(filter: OutlineFilter) -> Self {
        use proton_gallery_app_rs::{KindFilter as K, StorageFilter as S};
        Self {
            kind: match filter.kind {
                KindFilter::Any => K::Any,
                KindFilter::Photos => K::Photos,
                KindFilter::Videos => K::Videos,
                KindFilter::Screenshots => K::Screenshots,
                KindFilter::Panoramas => K::Panoramas,
            },
            storage: match filter.storage {
                StorageFilter::Any => S::Any,
                StorageFilter::PhoneOnly => S::PhoneOnly,
                StorageFilter::InProton => S::InProton,
            },
            favorites: filter.favorites,
        }
    }
}

/// How many favorites changed, and how many could not.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct FavoriteOutcome {
    pub changed: u64,
    pub failed: u64,
}

#[uniffi::export]
impl GalleryEngine {
    /// The outline of `view`, only the media `filter` keeps.
    pub fn outline_at(
        &self,
        view: LibraryView,
        filter: OutlineFilter,
    ) -> Result<Arc<ViewOutline>, GalleryError> {
        let outline =
            self.runtime
                .block_on(self.app.outline_matching(view.into(), filter.into(), false))?;
        Ok(Arc::new(ViewOutline(outline)))
    }

    /// The outline of a hidden album the phone's lock opened.
    pub fn unlocked_album_outline(
        &self,
        view: LibraryView,
        filter: OutlineFilter,
    ) -> Result<Arc<ViewOutline>, GalleryError> {
        let outline =
            self.runtime
                .block_on(self.app.outline_matching(view.into(), filter.into(), true))?;
        Ok(Arc::new(ViewOutline(outline)))
    }

    /// The records of `count` items from `start` of `outline`. An item removed
    /// since the outline was taken is `None`.
    pub fn outline_items(
        &self,
        outline: Arc<ViewOutline>,
        start: u32,
        count: u32,
    ) -> Result<Vec<Option<GalleryItem>>, GalleryError> {
        let items = self.runtime.block_on(self.app.outline_items(
            &outline.0,
            start as usize,
            count as usize,
        ))?;
        items
            .into_iter()
            .map(|item| item.map(GalleryItem::from_media).transpose())
            .collect()
    }

    /// Add Proton photos (their `asset_key`s) to the favorites, or take them
    /// out. Drive files and phone media have no Proton favorite and count as
    /// failed.
    pub fn set_favorite(
        &self,
        asset_keys: Vec<String>,
        favorite: bool,
    ) -> Result<FavoriteOutcome, GalleryError> {
        if asset_keys.len() > proton_gallery_app_rs::favorites::MAX_FAVORITE_ITEMS {
            return Err(proton_gallery_rs::Error::Invalid(
                "too many items to change at once".into(),
            )
            .into());
        }
        let keys = asset_keys
            .iter()
            .map(|key| {
                serde_json::from_str(key).map_err(|_| GalleryError::Operation {
                    detail: "Invalid photo identity".into(),
                })
            })
            .collect::<Result<Vec<AssetKey>, _>>()?;
        let outcome = self
            .runtime
            .block_on(self.app.set_favorite(keys, favorite))?;
        Ok(FavoriteOutcome {
            changed: outcome.changed,
            failed: outcome.failed,
        })
    }
}
