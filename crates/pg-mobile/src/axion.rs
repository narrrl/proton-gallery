//! The Axion build (the Android `axion` flavour): signing in to a self-hosted
//! Axion server.
//!
//! Axion is a self-hosted server that speaks the Proton Drive API. It is not
//! Proton. Only `--features axion` compiles this module; the Proton build
//! exports none of it and never contacts anything but Proton.
use crate::{GalleryEngine, GalleryError, diagnostics::Endpoint};
use axion_client::{Pinned, Server, ServerIdentity};
use proton_gallery_drive_rs::auth::CredentialVault;
use proton_gallery_drive_rs::connector::{Connection, ServerConnector};
use proton_sdk::config::ProtonClientConfiguration;
use std::path::PathBuf;
use std::sync::Arc;

/// Signs in to Axion servers through axion-client; Proton stays Proton.
#[derive(Debug, Default)]
pub struct AxionConnector;

#[async_trait::async_trait]
impl ServerConnector for AxionConnector {
    fn parse(&self, input: &str) -> Result<Option<String>, &'static str> {
        Server::parse(input)
            .map(|server| server.map(|server| server.base_url().to_owned()))
            .map_err(|_| address_problem(input))
    }

    async fn connect(
        &self,
        server: &str,
        base: ProtonClientConfiguration,
    ) -> Result<Connection, &'static str> {
        let server = Server::parse(server)
            .ok()
            .flatten()
            .ok_or("That isn’t an Axion server address.")?;
        let identity = ServerIdentity::probe(&server, &base)
            .await
            .map_err(connect_problem)?;
        let config = identity.configure(base, None).map_err(connect_problem)?;
        Ok(Connection {
            config,
            public_link_base: Some(identity.public_link_base().to_owned()),
            state: Some(identity.pinned().encode()),
        })
    }

    fn resume(
        &self,
        _server: &str,
        state: Option<&str>,
        base: ProtonClientConfiguration,
    ) -> Result<Connection, &'static str> {
        const UNREADABLE: &str = "The saved Axion server couldn’t be read. Sign in again.";
        let pinned = Pinned::decode(state.ok_or(UNREADABLE)?).map_err(|_| UNREADABLE)?;
        let config = pinned.configure(base).map_err(|_| UNREADABLE)?;
        Ok(Connection {
            config,
            public_link_base: Some(pinned.public_link_base.clone()),
            state: Some(pinned.encode()),
        })
    }
}

fn address_problem(input: &str) -> &'static str {
    let lower = input.trim().to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        "That isn’t a server address."
    } else {
        "A server address starts with https:// or http://."
    }
}

fn connect_problem(error: axion_client::Error) -> &'static str {
    match error {
        axion_client::Error::NotAxion(_) => "That server isn’t an Axion server.",
        axion_client::Error::ModulusKeyChanged { .. } => {
            "This server’s sign-in key changed. Ask its operator before signing in."
        }
        axion_client::Error::InvalidServer(_) => "That isn’t an Axion server address.",
        axion_client::Error::Proton(_) | axion_client::Error::Transport(_) => {
            "The server couldn’t be reached."
        }
        _ => "The server’s answer couldn’t be read.",
    }
}

/// Open the library with Axion sign-in available.
pub(crate) async fn open(
    root: PathBuf,
    vault: Arc<dyn CredentialVault>,
) -> proton_gallery_app_rs::Result<proton_gallery_app_rs::App> {
    proton_gallery_app_rs::App::open_with_connector(root, vault, Arc::new(AxionConnector)).await
}

/// The way to the account's Axion server, for the connection report.
pub(crate) fn endpoint(app: &proton_gallery_app_rs::App) -> Option<Endpoint> {
    let server = Server::parse(&app.account_server()?).ok()??;
    let origin = server.origin();
    let default = if origin.starts_with("http://") {
        80
    } else {
        443
    };
    let port = origin
        .rsplit_once(':')
        .filter(|(_, port)| !port.contains(']') && !port.starts_with("//"))
        .and_then(|(_, port)| port.parse().ok())
        .unwrap_or(default);
    Some(Endpoint {
        host: server.host().to_owned(),
        port,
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
                &proton_gallery_drive_rs::client_configuration(),
            ))
            .map_err(|error| problem(connect_problem(error)))?;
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

    #[test]
    fn a_saved_server_resumes_offline_and_never_verifies_with_proton() {
        let pinned = Pinned {
            server: "https://drive.example.org/".into(),
            modulus_key: None,
            public_link_base: "https://drive.example.org".into(),
        };
        let connection = AxionConnector
            .resume(
                "https://drive.example.org/",
                Some(&pinned.encode()),
                proton_gallery_drive_rs::client_configuration(),
            )
            .unwrap();
        assert_eq!(connection.config.base_url, "https://drive.example.org/");
        assert!(connection.config.verification_base.is_none());
    }
}
