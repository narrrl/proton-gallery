//! The Axion build (the Android `axion` flavour): signing in to a self-hosted
//! Axion server.
//!
//! Axion is a self-hosted server that speaks the Proton Drive API. It is not
//! Proton. Only `--features axion` compiles this module; the Proton build
//! exports none of it and never contacts anything but Proton.
use crate::{GalleryEngine, GalleryError, diagnostics::Endpoint};
use pg_axion::address_problem;
use pg_axion::axion_client::{Server, ServerIdentity};
use proton_gallery_drive_rs::auth::CredentialVault;
use std::path::PathBuf;
use std::sync::Arc;

/// Open the library with Axion sign-in available. The servers' pinned keys
/// are kept in `root`, across sign-outs.
pub(crate) async fn open(
    root: PathBuf,
    vault: Arc<dyn CredentialVault>,
) -> proton_gallery_app_rs::Result<proton_gallery_app_rs::App> {
    let connector = Arc::new(pg_axion::AxionConnector::in_root(&root));
    proton_gallery_app_rs::App::open_with_connector(
        root,
        vault,
        crate::client_configuration(),
        connector,
    )
    .await
}

/// The way to the account's Axion server, for the connection report.
pub(crate) fn endpoint(app: &proton_gallery_app_rs::App) -> Option<Endpoint> {
    let server = Server::parse(&app.account_server()?).ok()??;
    Some(Endpoint {
        host: server.host().to_owned(),
        port: server.port(),
        config: app.auth.client_configuration(),
        path: "axion/v1/server",
        label: "Axion API",
    })
}

/// A server address as typed in the sign-in form, checked.
#[derive(uniffi::Record)]
pub struct ServerCheck {
    /// Why the address can't be used; `None` when it can.
    pub error: Option<String>,
    /// Whether it is an Axion server rather than Proton.
    pub axion: bool,
    /// Whether the session would travel unencrypted (plain http off this device).
    pub plaintext: bool,
}

/// Check a server address the way sign-in will read it, without contacting it.
#[uniffi::export]
pub fn check_server(address: String) -> ServerCheck {
    match Server::parse(&address) {
        Ok(None) => ServerCheck {
            error: None,
            axion: false,
            plaintext: false,
        },
        Ok(Some(server)) => ServerCheck {
            error: None,
            axion: true,
            plaintext: server.is_plaintext(),
        },
        Err(_) => ServerCheck {
            error: Some(address_problem(&address).to_owned()),
            axion: true,
            plaintext: false,
        },
    }
}

#[uniffi::export]
impl GalleryEngine {
    /// Sign in on a server: empty, `proton` or a Proton address is Proton,
    /// anything else an Axion server.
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

    /// The host of the Axion server the account is on; `None` for Proton.
    pub fn account_server_host(&self) -> Option<String> {
        let server = Server::parse(&self.app.account_server()?).ok()??;
        Some(server.host().to_owned())
    }

    /// Ask an Axion server for its name, as its operator set it.
    pub fn server_name(&self, address: String) -> Result<String, GalleryError> {
        let problem = |detail: &str| GalleryError::Operation {
            detail: detail.to_owned(),
        };
        let server = Server::parse(&address)
            .map_err(|_| problem(address_problem(&address)))?
            .ok_or_else(|| problem("That is Proton’s address."))?;
        let identity = self
            .runtime
            .block_on(ServerIdentity::probe(
                &server,
                &crate::client_configuration(),
            ))
            .map_err(|error| problem(error.user_message()))?;
        Ok(identity.name().to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proton_addresses_stay_proton_and_others_are_checked() {
        assert!(!check_server("".into()).axion);
        assert!(!check_server("https://drive-api.proton.me".into()).axion);
        let axion = check_server("http://nas.example:8080".into());
        assert!(axion.axion && axion.plaintext && axion.error.is_none());
        assert_eq!(
            check_server("nas.example".into()).error.as_deref(),
            Some("A server address starts with https:// or http://.")
        );
    }
}
