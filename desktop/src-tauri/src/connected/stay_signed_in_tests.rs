/*!
Staying signed in through bad or no network, against the AuroBot stand-in behaving as AuroBot's
Better Auth does: a refresh token rotates as the request arrives, the old one sent again within
its window gets the same answer back, and sent again after it ends the whole sign-in
(`fake_aurobot::REUSE_WINDOW`, 120 s at the real one).

A sign-in ends only when AuroBot refuses it. No answer, a refused connection, a name that does not
resolve, a 5xx, a 429, a Wi-Fi network's sign-in page or a proxy's error page never ends it.

Only the library's public way in is used here: the sign-in, `access`, `after_refused`, `resume` and
the relay, as the app uses them.
*/

use super::credentials::{in_memory, Store};
use super::fake_aurobot::{FakeAuroBot, Shape, REUSE_WINDOW};
use super::relay::{Ended, Relay, COOKIE};
use super::sign_in::{resume, Session};
use super::{kind_of, Kind};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const ECHO: &str = "/api/v2/echo";

/// The AuroBot window: a relay's page, holding the relay's cookie as the window does once it has
/// come in through the entry.
struct Window {
    origin: String,
    cookie: String,
    client: reqwest::blocking::Client,
}

impl Window {
    fn enter(relay: &Relay) -> Self {
        let client = reqwest::blocking::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap();
        let entered = client.get(relay.entry()).send().unwrap();
        let set = entered.headers()["set-cookie"].to_str().unwrap().to_owned();
        let cookie = set.split(';').next().unwrap().to_owned();
        assert!(cookie.starts_with(&format!("{COOKIE}=")), "{set}");
        Self {
            origin: relay.origin(),
            cookie,
            client,
        }
    }

    /// The page asks AuroBot's API for something, and gets this status.
    fn ask(&self) -> u16 {
        self.client
            .get(format!("{}{ECHO}", self.origin))
            .header("cookie", &self.cookie)
            .send()
            .unwrap()
            .status()
            .as_u16()
    }
}

/// A sign-in and the relay the window shows AuroBot through, saying what it told the shell.
struct Showing {
    aurobot: FakeAuroBot,
    store: Store,
    session: Arc<Session>,
    relay: Relay,
    told: Arc<Mutex<Vec<Ended>>>,
    signed_in_with: String,
}

fn showing() -> Showing {
    let aurobot = FakeAuroBot::start(Shape::Current);
    let store = in_memory();
    let session = Arc::new(aurobot.sign_in(store.clone()));
    let signed_in_with = store.get(&aurobot.address()).unwrap().unwrap();
    let told = Arc::new(Mutex::new(Vec::new()));
    let telling = told.clone();
    let relay = Relay::start(session.clone(), None, move |why| {
        telling.lock().unwrap().push(why)
    })
    .unwrap();
    Showing {
        aurobot,
        store,
        session,
        relay,
        told,
        signed_in_with,
    }
}

impl Showing {
    fn stored(&self) -> String {
        self.store
            .get(&self.aurobot.address())
            .unwrap()
            .expect("the sign-in was forgotten")
    }

    fn ended(&self) -> bool {
        self.told.lock().unwrap().contains(&Ended::SessionEnded)
    }

    /// How many token requests carried `refresh`.
    fn sent(&self, refresh: &str) -> usize {
        self.aurobot
            .token_requests()
            .iter()
            .filter(|request| request.get("refresh_token").map(String::as_str) == Some(refresh))
            .count()
    }
}

/// A little past the stand-in's window, as a person who comes back to the window minutes later.
fn past_the_window() {
    std::thread::sleep(REUSE_WINDOW + Duration::from_millis(700));
}

/**
The network drops in the middle of a refresh: AuroBot rotates the refresh token as the request
arrives and its answer never comes back, twice in a row. The page is told AuroBot can't be reached,
and nothing else. The person comes back after AuroBot's window has passed: the next page works, the
store holds the token AuroBot gave, and the token it replaced is never sent again.

Before: the old token was kept and sent at the next use, after the window, and AuroBot ended the
sign-in.
*/
#[test]
fn the_network_dropping_mid_refresh_keeps_the_sign_in_and_the_next_use_works() {
    let rig = showing();
    let window = Window::enter(&rig.relay);
    assert_eq!(window.ask(), 200);

    // The hour is over at AuroBot, and the next two answers of its token endpoint are lost.
    rig.aurobot.expire_access_tokens();
    rig.aurobot.drop_token_answers(2);
    let status = window.ask();
    eprintln!("the page, while the refresh's answer was lost: {status}");
    assert_eq!(status, 502, "the page is told AuroBot can't be reached");
    assert!(!rig.ended(), "the sign-in ended on a lost answer");

    past_the_window();
    let status = window.ask();
    eprintln!("the page, after the window: {status}");
    assert_eq!(status, 200, "the next use after the drop");
    assert!(!rig.ended(), "the sign-in ended");
    assert_eq!(
        rig.aurobot.families_ended(),
        0,
        "AuroBot saw the old token reused"
    );
    let stored = rig.stored();
    assert_ne!(
        stored, rig.signed_in_with,
        "the store holds the replaced token"
    );
    assert!(
        rig.aurobot.refresh_works(&stored),
        "the stored token is not current"
    );

    // From here on the replaced token is never sent again: not by a request's refresh, and not by
    // the sign-out's revocation.
    let old_sent = rig.sent(&rig.signed_in_with);
    rig.aurobot.expire_access_tokens();
    assert_eq!(window.ask(), 200);
    assert_eq!(rig.sent(&rig.signed_in_with), old_sent);
    let latest = rig.stored();
    rig.session.sign_out(|_| Ok(())).unwrap();
    let revoked: Vec<String> = rig
        .aurobot
        .revoke_requests()
        .iter()
        .map(|request| request["token"].clone())
        .collect();
    assert!(revoked.contains(&latest), "{revoked:?}");
    assert!(!revoked.contains(&rig.signed_in_with), "{revoked:?}");
}

/**
A refresh's answer is lost and nothing else needs a token for a while: the app sends the same token
again by itself, within AuroBot's window, takes the answer and stores the new token. No other
request is needed to claim it.

Before: nothing was sent until the next use, which came after the window.
*/
#[test]
fn a_lost_refresh_answer_is_claimed_with_no_other_request_coming() {
    let aurobot = FakeAuroBot::start(Shape::Current);
    let store = in_memory();
    let session = aurobot.sign_in(store.clone());
    let address = aurobot.address();
    let signed_in_with = store.get(&address).unwrap().unwrap();
    let access = session.access().unwrap();

    aurobot.expire_access_tokens();
    aurobot.drop_token_answers(1);
    let problem = session
        .after_refused(&access)
        .expect_err("the answer was lost");
    assert_eq!(kind_of(&problem), Some(Kind::Unreachable));
    assert!(
        !aurobot.refresh_works(&signed_in_with),
        "the stand-in rotated it"
    );

    // Nothing else happens until the window is over.
    past_the_window();
    let stored = store
        .get(&address)
        .unwrap()
        .expect("the sign-in was forgotten");
    eprintln!(
        "after the window: replayed {} time(s), the store holds the new token: {}",
        aurobot.replayed().len(),
        stored != signed_in_with
    );
    assert_ne!(stored, signed_in_with, "the lost answer was never claimed");
    assert!(aurobot.refresh_works(&stored));
    assert_eq!(aurobot.replayed(), std::slice::from_ref(&signed_in_with));
    assert_eq!(aurobot.families_ended(), 0);

    // The next use has the token AuroBot gave, without asking for another.
    let asked = aurobot.token_requests().len();
    let now = session.access().expect("still signed in");
    assert!(aurobot.honours(&now));
    assert_eq!(aurobot.token_requests().len(), asked);
}

/**
Offline for far longer than AuroBot's window, with every connection refused, so nothing reached
AuroBot: the sign-in is kept the whole time, while the app runs and at a launch, and works as soon
as the network is back. A name that does not resolve is the same.
*/
#[test]
fn offline_for_far_longer_than_the_window_keeps_the_sign_in_and_it_works_when_back() {
    // While running: the page asks now and then, and is told AuroBot can't be reached.
    let rig = showing();
    let window = Window::enter(&rig.relay);
    assert_eq!(window.ask(), 200);
    let kept = rig.stored();
    rig.aurobot.go_offline();
    rig.aurobot.expire_access_tokens();
    let until = Instant::now() + REUSE_WINDOW * 3;
    let mut asked = 0;
    while Instant::now() < until {
        assert_eq!(window.ask(), 502);
        let access = rig.session.access().unwrap();
        let refused = rig.session.after_refused(&access).expect_err("offline");
        assert_eq!(kind_of(&refused), Some(Kind::Unreachable));
        asked += 1;
        std::thread::sleep(Duration::from_millis(300));
    }
    eprintln!("offline for {:?}, asked {asked} times", REUSE_WINDOW * 3);
    assert!(!rig.ended(), "the sign-in ended while offline");
    assert_eq!(rig.stored(), kept, "the stored token changed while offline");
    rig.aurobot.come_back_online();
    assert_eq!(window.ask(), 200, "back online");
    assert!(!rig.ended());
    assert_eq!(rig.aurobot.families_ended(), 0);

    // At a launch: offline the whole time, then back.
    let (address, metadata) = (rig.aurobot.address(), rig.aurobot.metadata());
    let saved = rig.stored();
    rig.aurobot.go_offline();
    let until = Instant::now() + REUSE_WINDOW * 3;
    while Instant::now() < until {
        let problem = resume(&address, &metadata, rig.store.clone()).expect_err("offline");
        assert_eq!(kind_of(&problem), Some(Kind::Unreachable));
        assert_eq!(rig.stored(), saved);
        std::thread::sleep(Duration::from_millis(300));
    }
    // A name that does not resolve sends nothing either.
    let mut nowhere = metadata.clone();
    nowhere.token_endpoint = "http://aurobot.invalid/api/auth/oauth2/token".into();
    let problem = resume(&address, &nowhere, rig.store.clone()).expect_err("no such name");
    assert_eq!(kind_of(&problem), Some(Kind::Unreachable));
    assert_eq!(rig.stored(), saved);
    rig.aurobot.come_back_online();
    let resumed = resume(&address, &metadata, rig.store.clone()).expect("back online");
    assert!(rig.aurobot.honours(&resumed.access().unwrap()));
    assert_eq!(rig.aurobot.families_ended(), 0);
}

/**
Only AuroBot refusing the grant ends the sign-in, and the relay says so once, with the sentence that
says why. A 5xx, a gateway's page, a Wi-Fi network's sign-in page (a 200 or a 302 to its own page)
and a proxy's error page keep it: the page is told AuroBot can't be reached, and once AuroBot
answers again the next use works.
*/
#[test]
fn only_aurobot_refusing_the_grant_ends_the_sign_in_and_it_says_why() {
    for (status, what) in [
        (500, "AuroBot failing"),
        (502, "a gateway's page"),
        (503, "a proxy's error page"),
        (504, "a gateway timing out"),
        (200, "a Wi-Fi sign-in page"),
        (302, "a Wi-Fi sign-in redirect"),
        (407, "a proxy asking for its own sign-in"),
    ] {
        let rig = showing();
        let window = Window::enter(&rig.relay);
        rig.aurobot.expire_access_tokens();
        rig.aurobot.token_endpoint_answers(Some((status, None)));
        assert_eq!(window.ask(), 502, "{what}");
        assert!(!rig.ended(), "{what} ended the sign-in");
        rig.aurobot.token_endpoint_answers(None);
        assert_eq!(window.ask(), 200, "{what}: once AuroBot answers again");
        assert!(rig.aurobot.refresh_works(&rig.stored()), "{what}");
    }

    let rig = showing();
    let window = Window::enter(&rig.relay);
    rig.aurobot.end_sessions();
    assert_eq!(window.ask(), 401);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !rig.ended() {
        assert!(Instant::now() < deadline, "the relay never said it ended");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(rig.store.get(&rig.aurobot.address()).unwrap(), None);
    let host = rig.session.host().to_owned();
    let said = rig.session.access().expect_err("ended").said;
    assert_eq!(
        said,
        format!(
            "The AuroBot at {host} ended your sign-in. You may have signed out somewhere else, \
             or an admin changed your access. Sign in again to keep going."
        )
    );
}
