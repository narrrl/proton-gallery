use super::*;

#[uniffi::export(callback_interface)]
pub trait SessionVault: Send + Sync {
    fn load(&self) -> Result<Option<Vec<u8>>, GalleryError>;
    fn save(&self, bytes: Vec<u8>) -> Result<(), GalleryError>;
    fn clear(&self) -> Result<(), GalleryError>;
}
impl From<uniffi::UnexpectedUniFFICallbackError> for GalleryError {
    fn from(_: uniffi::UnexpectedUniFFICallbackError) -> Self {
        Self::Operation {
            detail: "Secure session storage is unavailable.".into(),
        }
    }
}
pub struct PlatformVault(pub Box<dyn SessionVault>);
impl CredentialVault for PlatformVault {
    fn load(&self) -> proton_gallery_drive_rs::auth::Result<Option<Vec<u8>>> {
        self.0
            .load()
            .map_err(|_| AuthError("Your saved session couldn’t be read securely. Sign in again."))
    }
    fn save(&self, bytes: &[u8]) -> proton_gallery_drive_rs::auth::Result<()> {
        self.0.save(bytes.to_vec()).map_err(|_|AuthError("Your session couldn’t be saved securely. Check available device storage and try again."))
    }
    fn clear(&self) -> proton_gallery_drive_rs::auth::Result<()> {
        self.0
            .clear()
            .map_err(|_| AuthError("The saved session couldn’t be removed. Try signing out again."))
    }
}
pub struct TransientVault;
impl CredentialVault for TransientVault {
    fn load(&self) -> proton_gallery_drive_rs::auth::Result<Option<Vec<u8>>> {
        Ok(None)
    }
    fn save(&self, _: &[u8]) -> proton_gallery_drive_rs::auth::Result<()> {
        Err(AuthError("A secure platform vault is required to sign in."))
    }
    fn clear(&self) -> proton_gallery_drive_rs::auth::Result<()> {
        Ok(())
    }
}
impl From<AuthError> for GalleryError {
    fn from(e: AuthError) -> Self {
        Self::Operation {
            detail: e.to_string(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum SignInStage {
    SignedOut,
    SecondFactor,
    MailboxPassword,
    Verification,
    Connected,
}
#[derive(uniffi::Record)]
pub struct AccountStatus {
    pub stage: SignInStage,
    pub username: String,
    pub verification_url: Option<String>,
    pub persistence_failed: bool,
    /// The host of the self-hosted server the account is on; `None` for Proton.
    #[uniffi(default = None)]
    pub server_host: Option<String>,
}

impl From<proton_gallery_app_rs::AccountState> for AccountStatus {
    fn from(state: proton_gallery_app_rs::AccountState) -> Self {
        Self {
            stage: match state.stage {
                proton_gallery_app_rs::SignInStage::SignedOut => SignInStage::SignedOut,
                proton_gallery_app_rs::SignInStage::SecondFactor => SignInStage::SecondFactor,
                proton_gallery_app_rs::SignInStage::MailboxPassword => SignInStage::MailboxPassword,
                proton_gallery_app_rs::SignInStage::Verification => SignInStage::Verification,
                proton_gallery_app_rs::SignInStage::Connected => SignInStage::Connected,
            },
            username: state.username,
            verification_url: state.verification_url,
            persistence_failed: state.persistence_failed,
            server_host: None,
        }
    }
}

/// A server address as typed in the sign-in form, checked.
#[derive(uniffi::Record)]
pub struct ServerCheck {
    /// Why the address can't be used; `None` when it can.
    pub error: Option<String>,
    /// Whether it is a self-hosted server rather than Proton.
    pub self_hosted: bool,
    /// Whether the session would travel unencrypted (plain http off this device).
    pub plaintext: bool,
}

/// Check a server address the way sign-in will read it.
#[uniffi::export]
pub fn check_server(address: String) -> ServerCheck {
    match proton_gallery_drive_rs::server::parse(&address) {
        Ok(None) => ServerCheck {
            error: None,
            self_hosted: false,
            plaintext: false,
        },
        Ok(Some(base)) => ServerCheck {
            error: None,
            self_hosted: true,
            plaintext: proton_gallery_drive_rs::server::is_plaintext(&base),
        },
        Err(error) => ServerCheck {
            error: Some(error.to_string()),
            self_hosted: true,
            plaintext: false,
        },
    }
}

#[derive(uniffi::Record)]
pub struct PhotosSyncStatus {
    pub revision: u64,
    pub last_success: Option<i64>,
    pub more: bool,
    pub retry: bool,
}

impl From<proton_gallery_app_rs::PhotosSyncStatus> for PhotosSyncStatus {
    fn from(status: proton_gallery_app_rs::PhotosSyncStatus) -> Self {
        Self {
            revision: status.revision,
            last_success: status.last_success,
            more: status.more,
            retry: status.retry,
        }
    }
}

#[uniffi::export]
impl GalleryEngine {
    pub fn restore_session(&self) -> Result<(), GalleryError> {
        self.runtime.block_on(self.app.restore_session())?;
        Ok(())
    }
    pub fn account_status(&self) -> AccountStatus {
        AccountStatus {
            server_host: self.account_server_host(),
            ..self.app.account_state().into()
        }
    }
    pub fn sign_in(&self, username: String, password: String) -> Result<(), GalleryError> {
        self.sign_in_at(String::new(), username, password)
    }
    /// Sign in on a server: empty or `proton` is Proton, anything else a
    /// self-hosted server such as Axion.
    pub fn sign_in_at(
        &self,
        server: String,
        username: String,
        password: String,
    ) -> Result<(), GalleryError> {
        let password = zeroize::Zeroizing::new(password);
        self.runtime
            .block_on(self.app.sign_in_at(&server, username, password))?;
        Ok(())
    }
    /// The host of the self-hosted server the account is on; `None` for Proton.
    pub fn account_server_host(&self) -> Option<String> {
        self.app
            .account_server()
            .map(|base| proton_gallery_drive_rs::server::host(&base).to_owned())
    }
    pub fn submit_second_factor(&self, code: String) -> Result<(), GalleryError> {
        self.runtime.block_on(self.app.submit_second_factor(code))?;
        Ok(())
    }
    pub fn submit_mailbox_password(&self, password: String) -> Result<(), GalleryError> {
        let password = zeroize::Zeroizing::new(password);
        self.runtime
            .block_on(self.app.submit_mailbox_password(password))?;
        Ok(())
    }
    pub fn submit_verification(&self, token: String) -> Result<(), GalleryError> {
        self.runtime.block_on(self.app.submit_verification(token))?;
        Ok(())
    }
    pub fn cancel_sign_in(&self) -> Result<(), GalleryError> {
        self.runtime.block_on(self.app.cancel_sign_in())?;
        Ok(())
    }
    /// Sign out and forget what the catalog knew of the account.
    pub fn sign_out(&self) -> Result<(), GalleryError> {
        Ok(self.runtime.block_on(self.app.sign_out())?)
    }
    /// Media indexed so far by the running Photos sync.
    pub fn sync_progress(&self) -> u64 {
        self.indexed.load(Ordering::Relaxed)
    }
    /// Media indexed so far by the running Drive gallery add or refresh.
    pub fn drive_progress(&self) -> u64 {
        self.drive_indexed.load(Ordering::Relaxed)
    }
    pub fn sync_photos(&self, repair: bool) -> Result<PhotosSyncStatus, GalleryError> {
        Ok(self
            .runtime
            .block_on(self.app.sync_photos_batch(repair, |_| {}))?
            .into())
    }

    pub fn photos_sync_status(&self) -> Result<PhotosSyncStatus, GalleryError> {
        Ok(self.runtime.block_on(self.app.photos_sync_status())?.into())
    }

    pub fn sync_gallery_settings(&self) -> Result<bool, GalleryError> {
        Ok(self
            .runtime
            .block_on(self.app.refresh_gallery_configuration(true))?)
    }

    pub fn poll_gallery_settings(&self) -> Result<Option<bool>, GalleryError> {
        Ok(self
            .runtime
            .block_on(self.app.poll_gallery_configuration(true))?)
    }

    pub fn photo_album_exists(&self, id: String) -> Result<bool, GalleryError> {
        let Some(account) = self.app.auth.account_id() else {
            return Ok(false);
        };
        Ok(self
            .runtime
            .block_on(self.catalog.photo_album(account, SourceId::new(id)?))?
            .is_some())
    }

    pub fn gallery_visibility_ready(&self) -> Result<bool, GalleryError> {
        Ok(self
            .runtime
            .block_on(self.app.gallery_visibility_cached())?)
    }
    /// Small decrypted previews stay in the caller's bounded memory cache.
    ///
    /// Async so a grid tile that scrolls away cancels its fetch: dropping
    /// the UniFFI future drops the network work and frees the caller's slot
    /// at once, instead of holding a thread until the fetch ends.
    pub async fn photo_thumbnail(
        self: Arc<Self>,
        key: String,
    ) -> Result<Option<Vec<u8>>, GalleryError> {
        let key = parse_key(&key)?;
        let started = std::time::Instant::now();
        let mut fetch = std::pin::pin!(self.app.thumbnail(&key));
        let result = std::future::poll_fn(|cx| {
            let _guard = self.runtime.enter();
            std::future::Future::poll(fetch.as_mut(), cx)
        })
        .await;
        // Failures are otherwise only a blank tile; slow fetches show where
        // loading time goes. Neither line names the photo.
        let elapsed = started.elapsed().as_millis();
        match &result {
            Err(error) => log::warn!("thumbnail failed after {elapsed} ms: {error}"),
            Ok(None) => log::debug!("thumbnail missing after {elapsed} ms"),
            Ok(Some(_)) if elapsed >= 2000 => log::info!("thumbnail took {elapsed} ms"),
            Ok(Some(_)) => {}
        }
        Ok(result?)
    }
    pub fn remember_photo_shape(
        &self,
        key: String,
        width: u32,
        height: u32,
    ) -> Result<(), GalleryError> {
        let key = parse_key(&key)?;
        Ok(self
            .runtime
            .block_on(self.app.remember_shape(key, width, height))?)
    }
}

/// An asset identity sent by the app as JSON.
pub(crate) fn parse_key(key: &str) -> Result<AssetKey, GalleryError> {
    serde_json::from_str(key).map_err(|_| GalleryError::Operation {
        detail: "Invalid photo identity".into(),
    })
}
