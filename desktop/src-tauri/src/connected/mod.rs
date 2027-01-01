/*!
AuroBot Desktop connected to an AuroBot that runs somewhere else.

The person types one address. The app signs in to that AuroBot in the system browser (OAuth 2.1
authorization code with PKCE and a loopback redirect, `sign_in`), keeps the sign-in in the operating
system's credential store (`credentials`), and shows that AuroBot's own pages in the window through
a relay on `127.0.0.1` (`relay`), which is the only thing that ever holds a token. Nothing of a local
installation is started, read or written while the app is connected.

- `choice`: which of the two the person chose, in `connection.json`.
- `address`: a typed address made into one the app can use, and checked to be an AuroBot it can
  connect to.
- `cloud`: AuroBot Cloud's names, and its staging copy's.
- `sign_in`: the browser sign-in, the token exchange, refresh and sign-out.
- `credentials`: the refresh token, in Keychain, Credential Manager or the Secret Service.
- `relay`: the loopback HTTP server the window loads.
- `window`: an AuroBot that supports it signs the window itself in, with its own session cookie on
  its own origin, and the window loads that origin with no relay and no token of this app's.
*/

pub mod about;
pub mod address;
pub mod choice;
pub mod cloud;
pub mod credentials;
pub mod relay;
pub mod sign_in;
pub mod window;

// The file's name ends in `_tests.rs` so the repository's scan of hand-written server addresses
// (api/client-boundary.test.ts) reads it as the test stand-in it is.
#[cfg(test)]
#[path = "fake_aurobot_tests.rs"]
pub(crate) mod fake_aurobot;

#[cfg(test)]
mod stay_signed_in_tests;

#[cfg(test)]
#[path = "window_e2e_tests.rs"]
mod window_e2e;

use crate::problem::Problem;

/// The public client this app signs in as. It has no secret.
pub const CLIENT_ID: &str = "aurobot-desktop-oauth";

/// Why a connection could not be made or kept, for the window to choose what to offer next. The
/// sentence for each is written here, once, and the window shows it as given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    AddressInvalid,
    Unreachable,
    /// That AuroBot answered, and is over its limit for now (429, `rate_limited`). Not
    /// `Unreachable`, and never a sign-in that ended: the window offers Try again.
    Busy,
    NotAuroBot,
    SinglePerson,
    TooOld,
    /// This app is older than that AuroBot serves: the window offers this app's own update.
    AppTooOld,
    /// The same, for a minimum that AuroBot raised because of a security problem.
    AppTooOldSecurity,
    SignInCancelled,
    SignInFailed,
    /// The window's page could not trade the browser's one-time code for its session: the code was
    /// past its time, used, or not this sign-in's (`window`). Signing in again gets a new one.
    SignInExpired,
    /// Signed in, and then the AuroBot refused the new sign-in on the app's screens (401 or 403).
    AccessRefused,
    SessionEnded,
    CredentialStore,
}

impl Kind {
    pub fn id(self) -> &'static str {
        match self {
            Kind::AddressInvalid => "address-invalid",
            Kind::Unreachable => "unreachable",
            Kind::Busy => "busy",
            Kind::NotAuroBot => "not-aurobot",
            Kind::SinglePerson => "single-person",
            Kind::TooOld => "too-old",
            Kind::AppTooOld => crate::client_version::APP_TOO_OLD,
            Kind::AppTooOldSecurity => crate::client_version::APP_TOO_OLD_SECURITY,
            Kind::SignInCancelled => "sign-in-cancelled",
            Kind::SignInFailed => "sign-in-failed",
            Kind::SignInExpired => "sign-in-expired",
            Kind::AccessRefused => "access-refused",
            Kind::SessionEnded => "session-ended",
            Kind::CredentialStore => "credential-store",
        }
    }

    /// The sentence for the person. `host` is the AuroBot's, as they typed it.
    pub fn said(self, host: &str) -> String {
        match self {
            Kind::AddressInvalid => "That isn't an address AuroBot can connect to. Use one that \
                                     starts with https://, such as https://aurobot.example.com."
                .into(),
            Kind::Unreachable => format!(
                "AuroBot couldn't reach {host}. Check the address and your network, then try again."
            ),
            Kind::Busy => format!(
                "The AuroBot at {host} is getting a lot of requests right now. Try again in a \
                 moment."
            ),
            Kind::NotAuroBot => format!(
                "There's no AuroBot at {host}. Check the address with whoever runs your AuroBot."
            ),
            Kind::SinglePerson => format!(
                "The AuroBot at {host} is set up for one person on its own computer, so the app \
                 can't connect to it."
            ),
            Kind::TooOld => format!(
                "The AuroBot at {host} is on a release this app can't connect to yet. Ask whoever \
                 runs it to update AuroBot, or open it in your browser."
            ),
            Kind::AppTooOld => format!(
                "The AuroBot at {host} needs a newer version of this app. Update AuroBot, then \
                 connect again."
            ),
            Kind::AppTooOldSecurity => crate::client_version::SECURITY_UPDATE.into(),
            Kind::SignInCancelled => "Sign-in didn't finish. Try again when you're ready.".into(),
            Kind::SignInFailed => format!(
                "AuroBot couldn't sign you in at {host}. Try again, or ask whoever runs your AuroBot."
            ),
            Kind::SignInExpired => {
                format!("Your sign-in at {host} didn't go through. Sign in again to keep going.")
            }
            Kind::AccessRefused => format!(
                "You signed in, but the AuroBot at {host} didn't let this app in. Ask whoever runs \
                 it to give you access, then sign in again."
            ),
            // Said only when that AuroBot refused the sign-in itself: never for a network that
            // dropped, which keeps it. Why it refused is that AuroBot's to know, so the usual
            // reasons are named.
            Kind::SessionEnded => format!(
                "The AuroBot at {host} ended your sign-in. You may have signed out somewhere \
                 else, or an admin changed your access. Sign in again to keep going."
            ),
            Kind::CredentialStore => if cfg!(windows) {
                "AuroBot couldn't save your sign-in on this computer. Check Windows Credential \
                 Manager, then try again."
            } else {
                "AuroBot couldn't save your sign-in on this computer. Unlock your keychain, then \
                 try again."
            }
            .into(),
        }
    }

    /// The problem the window is given: the sentence, this kind, and `detail` for the log. Never a
    /// token: callers pass a status, an error code or a transport error.
    pub fn problem(self, host: &str, detail: impl Into<String>) -> Problem {
        let mut problem = Problem::with(self.said(host), detail);
        problem.kind = Some(self.id());
        problem
    }
}

/// Which kind a problem from this module is, when it is one.
pub fn kind_of(problem: &Problem) -> Option<Kind> {
    [
        Kind::AddressInvalid,
        Kind::Unreachable,
        Kind::Busy,
        Kind::NotAuroBot,
        Kind::SinglePerson,
        Kind::TooOld,
        Kind::AppTooOld,
        Kind::AppTooOldSecurity,
        Kind::SignInCancelled,
        Kind::SignInFailed,
        Kind::SignInExpired,
        Kind::AccessRefused,
        Kind::SessionEnded,
        Kind::CredentialStore,
    ]
    .into_iter()
    .find(|kind| problem.kind == Some(kind.id()))
}

/// The host of a normalised address, as the sentences name it: `aurobot.example.com`, with its
/// port when it has one.
pub fn host_of(address: &str) -> String {
    reqwest::Url::parse(address)
        .ok()
        .and_then(|url| {
            let host = url.host_str()?.to_owned();
            Some(match url.port() {
                Some(port) => format!("{host}:{port}"),
                None => host,
            })
        })
        .unwrap_or_else(|| address.to_owned())
}

/// A client for the few requests the shell itself makes to that AuroBot: short timeouts, a
/// redirect followed only while it stays on the same host, and this app named on every one
/// (`client_version`).
pub(crate) fn http() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(20))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            let same_host = attempt.previous().last().is_some_and(|from| {
                from.scheme() == attempt.url().scheme()
                    && from.host_str() == attempt.url().host_str()
                    && from.port_or_known_default() == attempt.url().port_or_known_default()
            });
            if same_host && attempt.previous().len() < 5 {
                attempt.follow()
            } else {
                attempt.stop()
            }
        }))
        .user_agent("AuroBot/desktop")
        .default_headers(crate::client_version::headers())
        .build()
        .map_err(|error| error.to_string())
}

/// A transport error without the address's query, which a sign-in address carries a code in.
pub(crate) fn transport(error: reqwest::Error) -> String {
    let error = error.without_url();
    let mut said = error.to_string();
    let mut source = std::error::Error::source(&error);
    while let Some(inner) = source {
        said.push_str(": ");
        said.push_str(&inner.to_string());
        source = inner.source();
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window reads `kind` beside the sentence, and the sentences are the agreed ones.
    #[test]
    fn a_problem_carries_its_kind_and_the_agreed_sentence() {
        let problem = Kind::Unreachable.problem("aurobot.example.com", "connection refused");
        let sent = serde_json::to_value(&problem).unwrap();
        assert_eq!(sent["kind"], "unreachable");
        assert_eq!(
            sent["said"],
            "AuroBot couldn't reach aurobot.example.com. Check the address and your network, then try again."
        );
        assert_eq!(sent["detail"], "connection refused");
        assert_eq!(kind_of(&problem), Some(Kind::Unreachable));
        // A problem from anywhere else carries none, and reads as it always did.
        let plain = serde_json::to_value(Problem::plain("AuroBot has stopped.")).unwrap();
        assert!(plain.get("kind").is_none());
        assert_eq!(
            Kind::SessionEnded.said("aurobot.example.com"),
            "The AuroBot at aurobot.example.com ended your sign-in. You may have signed out somewhere else, or an admin changed your access. Sign in again to keep going."
        );
        assert_eq!(
            Kind::TooOld.said("127.0.0.1:4000"),
            "The AuroBot at 127.0.0.1:4000 is on a release this app can't connect to yet. Ask whoever runs it to update AuroBot, or open it in your browser."
        );
        // This app too old for that AuroBot, as every AuroBot app says it (`shared/client-version.ts`).
        assert_eq!(
            Kind::AppTooOld.said("aurobot.example.com"),
            "The AuroBot at aurobot.example.com needs a newer version of this app. Update AuroBot, then connect again."
        );
        assert_eq!(
            Kind::AppTooOldSecurity.said("aurobot.example.com"),
            "This version of AuroBot has a security problem. Update to keep using it."
        );
        let insecure = Kind::AppTooOldSecurity.problem("aurobot.example.com", "security");
        assert_eq!(kind_of(&insecure), Some(Kind::AppTooOldSecurity));
        assert_eq!(
            serde_json::to_value(&insecure).unwrap()["kind"],
            "app-too-old-security"
        );
        let too_old = Kind::AppTooOld.problem("aurobot.example.com", "minimum 1.2.0");
        assert_eq!(kind_of(&too_old), Some(Kind::AppTooOld));
        assert_eq!(
            serde_json::to_value(&too_old).unwrap()["kind"],
            "app-too-old"
        );
        let refused = Kind::AccessRefused.problem("aurobot.example.com", "answered 403");
        assert_eq!(kind_of(&refused), Some(Kind::AccessRefused));
        assert_eq!(
            serde_json::to_value(&refused).unwrap()["kind"],
            "access-refused"
        );
        assert_eq!(
            refused.said,
            "You signed in, but the AuroBot at aurobot.example.com didn't let this app in. Ask whoever runs it to give you access, then sign in again."
        );
    }

    #[test]
    fn the_host_is_named_with_its_port_when_it_has_one() {
        assert_eq!(
            host_of("https://aurobot.example.com"),
            "aurobot.example.com"
        );
        assert_eq!(host_of("http://127.0.0.1:4000"), "127.0.0.1:4000");
        assert_eq!(host_of("http://[::1]:4000"), "[::1]:4000");
    }
}
