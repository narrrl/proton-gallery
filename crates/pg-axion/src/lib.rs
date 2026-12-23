//! Signing in to a self-hosted Axion server, the same way in the desktop and
//! the mobile Axion builds.
//!
//! Axion is a self-hosted server that speaks the Proton Drive API. It is not
//! Proton. Only the apps' `axion` feature depends on this crate; the Proton
//! builds never compile it.
//!
//! [`AxionConnector`] is the [`ServerConnector`] both apps install. Sign-in
//! and resume go through [`axion_client::connect`] and
//! [`axion_client::resume`]; the modulus key pinned at the first sign-in to a
//! server is kept in a [`Pins`] book in the app's data root
//! ([`PINS_FILE`]), which outlives sign-outs, so the next sign-in to that
//! server is checked against it.
//!
//! It also offers the server's hidden albums ([`AlbumPrivacy`]): a hidden
//! album and its photos are missing from every Proton listing, and the
//! gallery hides and shows albums on the server as well as in its own
//! settings.

use axion_client::{AxionSession, Pinned, Pins, Server, features};
use proton_gallery_drive_rs::connector::{AlbumPrivacy, Connection, ServerConnector};
use proton_sdk::config::ProtonClientConfiguration;
use proton_sdk::http::ApiHttpClient;
use proton_sdk::ids::NodeUid;
use proton_sdk::session::ProtonApiSession;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::sync::OnceCell;

pub use axion_client;

/// The pin book's file in an app's data root. Signing out keeps it.
pub const PINS_FILE: &str = "axion-pins.json";

/// Signs in to Axion servers through axion-client; Proton stays Proton.
#[derive(Debug)]
pub struct AxionConnector {
    /// Where the book is saved; `None` keeps it in memory only.
    file: Option<PathBuf>,
    pins: Mutex<Pins>,
    /// The signed-in session's hidden albums, by session ID, so the server
    /// is asked what it offers once per session.
    albums: Mutex<Option<(String, Arc<HiddenAlbums>)>>,
}

impl AxionConnector {
    /// A connector whose pin book lives in `root`, the app's data root.
    pub fn in_root(root: &Path) -> Self {
        let file = root.join(PINS_FILE);
        // A missing or unreadable book reads as empty: the next sign-in is a
        // first one again, which is what losing it means anyway.
        let pins = std::fs::read_to_string(&file)
            .map(|saved| Pins::decode(&saved))
            .unwrap_or_default();
        Self {
            file: Some(file),
            pins: Mutex::new(pins),
            albums: Mutex::new(None),
        }
    }

    /// A connector that forgets its pins when dropped.
    pub fn in_memory() -> Self {
        Self {
            file: None,
            pins: Mutex::new(Pins::default()),
            albums: Mutex::new(None),
        }
    }

    /// What was pinned for `server` at an earlier sign-in.
    pub fn earlier(&self, server: &Server) -> Option<Pinned> {
        self.pins.lock().unwrap().get(server).cloned()
    }

    /// Keep `pinned` in the book, and save the book if that changed it.
    pub fn remember(&self, pinned: Pinned) {
        let mut pins = self.pins.lock().unwrap();
        let before = pins.clone();
        pins.remember(pinned);
        if *pins != before
            && let Err(error) = self.save(&pins)
        {
            // Sign-in still works; only the next one goes unchecked.
            tracing::warn!("could not save the Axion pin book: {error}");
        }
    }

    fn save(&self, pins: &Pins) -> std::io::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        let dir = file.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(dir)?;
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        temp.write_all(pins.encode().as_bytes())?;
        temp.as_file().sync_all()?;
        temp.persist(file).map_err(|error| error.error)?;
        Ok(())
    }
}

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
        let server = axion_server(server)?;
        let earlier = self.earlier(&server);
        let connection = axion_client::connect(&server, base, earlier.as_ref())
            .await
            .map_err(|error| error.user_message())?;
        self.remember(connection.pinned.clone());
        Ok(Connection {
            config: connection.config,
            public_link_base: Some(connection.pinned.public_link_base.clone()),
            state: Some(connection.pinned.encode()),
        })
    }

    fn resume(
        &self,
        server: &str,
        state: Option<&str>,
        base: ProtonClientConfiguration,
    ) -> Result<Connection, &'static str> {
        let server = axion_server(server)?;
        let resumed =
            axion_client::resume(&server, base, state).map_err(|error| error.user_message())?;
        // A session signed in before the book was kept seeds it, so the
        // sign-in after the next sign-out is checked too.
        self.remember(resumed.pinned.clone());
        Ok(Connection {
            config: resumed.config,
            public_link_base: Some(resumed.pinned.public_link_base.clone()),
            state: Some(resumed.pinned.encode()),
        })
    }

    async fn album_privacy(
        &self,
        _server: &str,
        session: &ProtonApiSession,
    ) -> Result<Option<Arc<dyn AlbumPrivacy>>, &'static str> {
        let id = session.session_id().as_str().to_owned();
        let mut albums = self.albums.lock().unwrap();
        let hidden = match &*albums {
            Some((cached, hidden)) if *cached == id => hidden.clone(),
            _ => {
                let hidden = Arc::new(HiddenAlbums::new(session.http().clone()));
                *albums = Some((id, hidden.clone()));
                hidden
            }
        };
        Ok(Some(hidden))
    }
}

/// An Axion server's hidden albums. The server is asked what it offers on
/// first use, so a gallery that opens offline still opens; one without
/// hidden albums hides none and refuses to hide one.
pub struct HiddenAlbums {
    http: ApiHttpClient,
    axion: OnceCell<Option<AxionSession>>,
}

impl std::fmt::Debug for HiddenAlbums {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HiddenAlbums").finish_non_exhaustive()
    }
}

impl HiddenAlbums {
    fn new(http: ApiHttpClient) -> Self {
        Self {
            http,
            axion: OnceCell::new(),
        }
    }

    async fn axion(&self) -> Result<Option<&AxionSession>, &'static str> {
        let axion = self
            .axion
            .get_or_try_init(|| async {
                AxionSession::connect(&self.http)
                    .await
                    .map(|axion| axion.filter(|axion| axion.supports(features::HIDDEN_ALBUMS)))
            })
            .await
            .map_err(|error| {
                tracing::warn!("Axion capabilities: {error}");
                "Couldn’t reach the Axion server."
            })?;
        Ok(axion.as_ref())
    }
}

#[async_trait::async_trait]
impl AlbumPrivacy for HiddenAlbums {
    async fn hidden_albums(&self, volume: &str) -> Result<Vec<NodeUid>, &'static str> {
        let Some(axion) = self.axion().await? else {
            return Ok(vec![]);
        };
        let albums = axion.hidden_albums(volume).await.map_err(|error| {
            tracing::warn!("Axion hidden albums: {error}");
            "Couldn’t list the server’s hidden albums."
        })?;
        Ok(albums
            .into_iter()
            .map(|album| {
                NodeUid::new(
                    album.volume_id.as_str().into(),
                    album.link_id.as_str().into(),
                )
            })
            .collect())
    }

    async fn set_hidden(&self, album: &NodeUid, hidden: bool) -> Result<(), &'static str> {
        let Some(axion) = self.axion().await? else {
            return Err("This Axion server can’t hide albums. Update it to hide them there too.");
        };
        axion
            .set_album_hidden(album.volume_id.as_str(), album.link_id.as_str(), hidden)
            .await
            .map_err(|error| {
                tracing::warn!("Axion album visibility: {error}");
                "Couldn’t hide or show the album on the Axion server."
            })
    }

    async fn hidden_trash(&self, volume: &str) -> Result<Vec<NodeUid>, &'static str> {
        let Some(axion) = self.axion().await? else {
            return Ok(vec![]);
        };
        let links = axion.hidden_trash(volume).await.map_err(|error| {
            tracing::warn!("Axion hidden trash: {error}");
            "Couldn’t list the server’s hidden trash."
        })?;
        Ok(links
            .into_iter()
            .map(|link| NodeUid::new(volume.into(), link.as_str().into()))
            .collect())
    }

    async fn hide(&self, album: &NodeUid) -> Result<usize, &'static str> {
        let Some(axion) = self.axion().await? else {
            return Err("This Axion server can’t hide albums. Update it to hide them there too.");
        };
        axion
            .hide_album_skipping_blocked(album.volume_id.as_str(), album.link_id.as_str())
            .await
            .map(|skipped| skipped.len())
            .map_err(|error| {
                tracing::warn!("Axion album visibility: {error}");
                "Couldn’t hide the album on the Axion server."
            })
    }
}

fn axion_server(server: &str) -> Result<Server, &'static str> {
    Server::parse(server)
        .ok()
        .flatten()
        .ok_or("That isn’t an Axion server address.")
}

/// Why `input` can't be a server address, in words a sign-in form can show
/// while it is typed: a missing scheme gets its own hint.
pub fn address_problem(input: &str) -> &'static str {
    let lower = input.trim().to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        "That isn’t a server address."
    } else {
        "A server address starts with https:// or http://."
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> ProtonClientConfiguration {
        proton_gallery_drive_rs::client_configuration("0.0.0")
    }

    fn server(url: &str) -> Server {
        Server::parse(url).unwrap().unwrap()
    }

    fn pinned(url: &str, key: Option<&str>) -> Pinned {
        Pinned {
            server: server(url).base_url().to_owned(),
            modulus_key: key.map(str::to_owned),
            public_link_base: server(url).origin().to_owned(),
        }
    }

    #[test]
    fn proton_addresses_stay_proton_and_others_are_checked() {
        let connector = AxionConnector::in_memory();
        assert_eq!(connector.parse(""), Ok(None));
        assert_eq!(connector.parse("proton"), Ok(None));
        assert_eq!(connector.parse("https://drive-api.proton.me"), Ok(None));
        assert_eq!(
            connector.parse("https://drive.example.org"),
            Ok(Some("https://drive.example.org/".to_owned()))
        );
        assert_eq!(
            connector.parse("drive.example.org"),
            Err("A server address starts with https:// or http://.")
        );
    }

    #[test]
    fn a_saved_server_resumes_offline_and_never_verifies_with_proton() {
        let pinned = pinned("https://drive.example.org/", None);
        let connection = AxionConnector::in_memory()
            .resume("https://drive.example.org/", Some(&pinned.encode()), base())
            .unwrap();
        assert_eq!(connection.config.base_url, "https://drive.example.org/");
        assert!(connection.config.verification_base.is_none());
        assert_eq!(
            connection.public_link_base.as_deref(),
            Some("https://drive.example.org")
        );
    }

    #[test]
    fn a_session_from_before_pins_resumes_on_its_server() {
        let connection = AxionConnector::in_memory()
            .resume("https://nas.example/api/", None, base())
            .unwrap();
        assert_eq!(connection.config.base_url, "https://nas.example/api/");
        assert!(connection.config.verification_base.is_none());
        assert_eq!(
            connection.public_link_base.as_deref(),
            Some("https://nas.example")
        );
        assert!(connection.state.is_some());
    }

    #[test]
    fn a_pin_for_another_server_is_refused() {
        let other = pinned("https://elsewhere.example/", None);
        let error = AxionConnector::in_memory()
            .resume("https://nas.example/", Some(&other.encode()), base())
            .unwrap_err();
        assert_eq!(
            error,
            "The saved Axion server couldn’t be read. Sign in again."
        );
    }

    #[test]
    fn a_second_sign_in_to_the_same_server_is_checked_against_the_first_pin() {
        let root = tempfile::tempdir().unwrap();
        let nas = server("https://nas.example/");
        // The first sign-in pins the server's key.
        let first = AxionConnector::in_root(root.path());
        assert!(first.earlier(&nas).is_none());
        first.remember(pinned("https://nas.example/", Some("KEY")));
        // A later sign-in that saw no key doesn't drop it.
        first.remember(pinned("https://nas.example/", None));
        drop(first);
        // After a sign-out and a restart, the next sign-in gets the first pin.
        let second = AxionConnector::in_root(root.path());
        let earlier = second.earlier(&nas).unwrap();
        assert_eq!(earlier.modulus_key.as_deref(), Some("KEY"));
        assert!(second.earlier(&server("https://other.example/")).is_none());
    }

    #[test]
    fn resuming_a_session_seeds_the_pin_book() {
        let root = tempfile::tempdir().unwrap();
        AxionConnector::in_root(root.path())
            .resume("https://nas.example/", None, base())
            .unwrap();
        let again = AxionConnector::in_root(root.path());
        assert!(again.earlier(&server("https://nas.example/")).is_some());
    }

    #[test]
    fn an_unreadable_pin_book_is_empty() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join(PINS_FILE), "not json").unwrap();
        let connector = AxionConnector::in_root(root.path());
        assert!(connector.earlier(&server("https://nas.example/")).is_none());
    }
}
