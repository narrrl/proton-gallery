//! The Axion build: signing in to a self-hosted Axion server, and Axion's
//! colours and icon.
//!
//! Axion is a self-hosted server that speaks the Proton Drive API. It is not
//! Proton. Only `--features axion` compiles this module; the Proton build has
//! no server field and never contacts anything but Proton.
use crate::design::Colors;
use axion_client::{Pinned, Server, ServerIdentity};
use iced::widget::{button, column, text, text_input};
use iced::{Color, Element, Task, Theme, color};
use proton_gallery_drive_rs::connector::{Connection, ServerConnector};
use proton_sdk::config::ProtonClientConfiguration;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, OnceLock};
use std::time::Duration;

// ---------------------------------------------------------------- connector

/// The Axion build's keyring item and data directory, apart from the Proton
/// build's: a session made by one build is never resumed by the other.
pub const KEYRING_SERVICE: &str = "io.narl.protongallery.axion";
pub const DATA_SUBDIR: &str = "desktop-axion";

/// Signs in to Axion servers through axion-client; Proton stays Proton.
#[derive(Debug, Default)]
pub struct AxionConnector;

pub fn connector() -> Arc<dyn ServerConnector> {
    Arc::new(AxionConnector)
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

/// Why `input` can't be a server address, in a word the sign-in form can show.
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

/// Whether the signed-in account is on an Axion server.
pub fn on_axion(app: &proton_gallery_app_rs::App) -> bool {
    app.account_server().is_some()
}

// ---------------------------------------------------------------- sign-in field

/// The sign-in form's server field: folded away (Proton) until opened.
#[derive(Default)]
pub struct ServerField {
    open: bool,
    address: String,
    note: Note,
    request: u64,
    probe: Option<iced::task::Handle>,
}

#[derive(Default)]
enum Note {
    #[default]
    None,
    Checking,
    /// The server answered as Axion; its instance name, and whether plain
    /// http would carry the session.
    Named(String, bool),
    Problem(String),
}

#[derive(Debug, Clone)]
pub enum ServerMessage {
    Toggle,
    Address(String),
    Probed(u64, Result<String, String>),
}

impl ServerField {
    /// The address sign-in should use: empty for Proton.
    pub fn address(&self) -> String {
        if self.open {
            self.address.trim().to_owned()
        } else {
            String::new()
        }
    }

    /// Whether the address can be signed in to as typed.
    pub fn ready(&self) -> bool {
        !self.open || Server::parse(&self.address).is_ok()
    }

    /// The server's own name, once it answered: the form signs in to it.
    pub fn name(&self) -> Option<&str> {
        match &self.note {
            Note::Named(name, _) if self.open => Some(name),
            _ => None,
        }
    }

    pub fn update(&mut self, message: ServerMessage) -> Task<ServerMessage> {
        match message {
            ServerMessage::Toggle => {
                self.open = !self.open;
                self.check()
            }
            ServerMessage::Address(address) => {
                self.address = address;
                self.check()
            }
            ServerMessage::Probed(request, result) => {
                if request == self.request {
                    self.probe = None;
                    self.note = match result {
                        Ok(name) => Note::Named(
                            name,
                            Server::parse(&self.address)
                                .ok()
                                .flatten()
                                .is_some_and(|server| server.is_plaintext()),
                        ),
                        Err(problem) => Note::Problem(problem),
                    };
                }
                Task::none()
            }
        }
    }

    /// Ask the typed server who it is, once typing pauses.
    fn check(&mut self) -> Task<ServerMessage> {
        self.request += 1;
        if let Some(probe) = self.probe.take() {
            probe.abort();
        }
        let input = self.address.trim();
        if !self.open || input.is_empty() {
            self.note = Note::None;
            return Task::none();
        }
        let server = match Server::parse(input) {
            Ok(Some(server)) => server,
            // Proton's own addresses sign in to Proton.
            Ok(None) => {
                self.note = Note::None;
                return Task::none();
            }
            Err(_) => {
                self.note = Note::Problem(address_problem(input).to_owned());
                return Task::none();
            }
        };
        self.note = Note::Checking;
        let request = self.request;
        let (task, handle) = Task::perform(
            async move {
                tokio::time::sleep(Duration::from_millis(500)).await;
                ServerIdentity::probe(&server, &proton_gallery_drive_rs::client_configuration())
                    .await
                    .map(|identity| identity.name().to_owned())
                    .map_err(|error| connect_problem(error).to_owned())
            },
            move |result| ServerMessage::Probed(request, result),
        )
        .abortable();
        self.probe = Some(handle);
        task
    }

    /// The server field and its note, while open.
    pub fn view(&self) -> Option<Element<'_, ServerMessage>> {
        if !self.open {
            return None;
        }
        let mut field = column![
            text("Axion server").font(crate::design::MEDIUM).size(13),
            text_input("https://drive.example.org", &self.address)
                .on_input(ServerMessage::Address)
                .padding(14)
                .size(14)
                .style(crate::design::input),
        ]
        .spacing(14);
        let note = match &self.note {
            Note::None => None,
            Note::Checking => Some("Checking the server…".to_owned()),
            Note::Named(name, false) => Some(format!("Signing in to {name}.")),
            Note::Named(name, true) => Some(format!(
                "Signing in to {name}. Plain http sends your session unencrypted; photos stay end-to-end encrypted."
            )),
            Note::Problem(problem) => Some(problem.clone()),
        };
        if let Some(note) = note {
            field = field.push(text(note).size(12).style(crate::design::muted));
        }
        Some(field.into())
    }

    /// The switch between Proton and an Axion server.
    pub fn toggle(&self, busy: bool) -> Element<'_, ServerMessage> {
        button(
            text(if self.open {
                "Use Proton instead"
            } else {
                "Self-hosted Axion server…"
            })
            .size(13),
        )
        .on_press_maybe((!busy).then_some(ServerMessage::Toggle))
        .padding([6, 0])
        .style(button::text)
        .into()
    }
}

// ---------------------------------------------------------------- brand

/// Axion's magenta, as its wordmark wears it.
pub const MAGENTA: Color = color!(0xE8005F);
pub const RAISED_DARK: Color = color!(0x242124);
pub const TOOLBAR_LIGHT: Color = color!(0xFAF9FA);
pub const ADD_ICON_DARK: Color = color!(0x200510);
pub const ICON_PNG: &[u8] = include_bytes!("../../../images/axion-icon-512.png");

/// `--theme axion|proton`; unset follows the account's server.
static CHOSEN: OnceLock<bool> = OnceLock::new();
static ON_AXION: AtomicBool = AtomicBool::new(false);

/// Read `--theme` or `PROTON_GALLERY_THEME`. Later calls are ignored.
pub fn choose_theme(name: &str) -> Result<(), String> {
    let axion = match name.trim().to_ascii_lowercase().as_str() {
        "axion" => true,
        "proton" | "suite" | "default" => false,
        _ => return Err(format!("Unknown theme: {name}")),
    };
    let _ = CHOSEN.set(axion);
    Ok(())
}

/// Whether the window wears Axion's colours and icon.
pub fn wearing() -> bool {
    CHOSEN
        .get()
        .copied()
        .unwrap_or_else(|| ON_AXION.load(Ordering::Relaxed))
}

/// Follow the account's server when no theme was chosen. Sets the window
/// icon when the brand changed.
pub fn follow<T: Send + 'static>(app: Option<&proton_gallery_app_rs::App>) -> Task<T> {
    let before = wearing();
    ON_AXION.store(app.is_some_and(on_axion), Ordering::Relaxed);
    if wearing() == before {
        return Task::none();
    }
    match iced::window::icon::from_file_data(crate::design::icon_png(), None) {
        Ok(icon) => {
            iced::window::latest().and_then(move |id| iced::window::set_icon(id, icon.clone()))
        }
        Err(_) => Task::none(),
    }
}

/// The server's web app tokens (`web/app/css/tokens.css` in Axion).
pub fn colors(dark: bool) -> Colors {
    if dark {
        Colors {
            surface: color!(0x100E10),
            sidebar: color!(0x191719),
            muted: color!(0xBFB5BC),
            line: color!(0x383337),
            selected: color!(0x4A1630),
            accent: color!(0xFFD6E8),
            placeholder: color!(0x242124),
        }
    } else {
        Colors {
            surface: Color::WHITE,
            sidebar: color!(0xF5F4F5),
            muted: color!(0x60575D),
            line: color!(0xE4DFE2),
            selected: color!(0xFFE6F1),
            accent: color!(0xB40055),
            placeholder: color!(0xEFEDEF),
        }
    }
}

pub fn theme(mode: iced::theme::Mode) -> Theme {
    static LIGHT: LazyLock<Theme> = LazyLock::new(|| {
        Theme::custom(
            "Axion light",
            iced::theme::Palette {
                background: Color::WHITE,
                text: color!(0x201B20),
                primary: color!(0xB40055),
                success: color!(0x1F7A55),
                warning: color!(0x8C5200),
                danger: color!(0xC11C46),
            },
        )
    });
    static DARK: LazyLock<Theme> = LazyLock::new(|| {
        Theme::custom(
            "Axion dark",
            iced::theme::Palette {
                background: color!(0x100E10),
                text: color!(0xF6F2F5),
                primary: color!(0xFF5CAA),
                success: color!(0x6FD3A4),
                warning: color!(0xF2B65E),
                danger: color!(0xFF7896),
            },
        )
    });
    if mode == iced::theme::Mode::Dark {
        DARK.clone()
    } else {
        LIGHT.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> ProtonClientConfiguration {
        proton_gallery_drive_rs::client_configuration()
    }

    #[test]
    fn proton_addresses_stay_proton_and_others_are_checked() {
        let connector = AxionConnector;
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
        let pinned = Pinned {
            server: "https://drive.example.org/".into(),
            modulus_key: None,
            public_link_base: "https://drive.example.org".into(),
        };
        let connection = AxionConnector
            .resume("https://drive.example.org/", Some(&pinned.encode()), base())
            .unwrap();
        assert_eq!(connection.config.base_url, "https://drive.example.org/");
        assert!(connection.config.verification_base.is_none());
        assert_eq!(
            connection.public_link_base.as_deref(),
            Some("https://drive.example.org")
        );
        assert!(
            AxionConnector
                .resume("https://drive.example.org/", None, base())
                .is_err()
        );
    }

    #[test]
    fn the_field_signs_in_to_proton_until_opened() {
        let mut field = ServerField::default();
        let _ = field.update(ServerMessage::Address("https://drive.example.org".into()));
        assert_eq!(field.address(), "");
        let _ = field.update(ServerMessage::Toggle);
        assert_eq!(field.address(), "https://drive.example.org");
        let _ = field.update(ServerMessage::Address("drive.example.org".into()));
        assert!(!field.ready());
    }
}
