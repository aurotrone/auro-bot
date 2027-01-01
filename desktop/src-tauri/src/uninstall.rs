//! What the Windows uninstaller stops, and with "Delete the application data" removes, before it
//! removes AuroBot.
//!
//! Uninstalling AuroBot from Windows' Apps closed the app and left everything it runs behind:
//! AuroBot's Podman machine (`acquire::MACHINE`), AuroBot's containers in it and the backend's
//! cluster, with no app left to stop them. So the uninstaller first runs this app headless
//! (`NSIS_HOOK_PREUNINSTALL` in `windows/hooks.nsh`), as `aurobot-desktop.exe --stop-for-uninstall`,
//! with `--delete-data` added when the person ticked "Delete the application data".
//!
//! It stops what Stop stops, then AuroBot's own machine, and nothing else:
//! - AuroBot's containers, with Compose (`stack::down`), on the engine the installation runs on;
//! - the backend, with the CLI's `local stop`, and only when AuroBot created it;
//! - AuroBot's machine, `aurobot`, when there is one.
//!
//! Deleting the data also removes what a new installation would otherwise find and take for its own:
//! the backend AuroBot created (the CLI's `local delete`), AuroBot's machine, and AuroBot's files in
//! the installation folder with its downloads in `~\AuroBot\aurobot-engine` (`remove_installation`).
//! Box I found why: with the machine gone and the folder left complete, the next install opened on
//! a Start that could never work. Otherwise the machine is left stopped, with everything in it and
//! the downloads kept, so installing AuroBot again finds it.
//!
//! The person's own machines and containers are never touched. An AuroBot that ran in a machine of
//! theirs has its containers taken down there, and their machine is left running.
//!
//! Not on an update: the installer runs the old uninstaller with `/UPDATE`, and the hook then leaves
//! everything running for the new version.

use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use crate::engine::Address;

/// The argument the uninstaller starts the app with.
pub const COMMAND: &str = "--stop-for-uninstall";

/// Added when the person ticked "Delete the application data".
pub const DELETE_DATA: &str = "--delete-data";

/// How long the whole stop may take before the uninstaller goes on without it. The backend's stop
/// alone may take two minutes (`local_eval::Limits::for_quit`).
pub const LIMIT: Duration = Duration::from_secs(5 * 60);

/// What the uninstaller asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked {
    pub delete_data: bool,
}

/// The uninstaller's request, from the program's arguments (the program first), or `None` for any
/// other launch. Anything after `--stop-for-uninstall` but `--delete-data` is passed over: a run the
/// uninstaller started must never open the app's window.
pub fn asked(args: &[OsString]) -> Option<Asked> {
    let mut rest = args.iter().skip(1);
    if rest.next()? != COMMAND {
        return None;
    }
    Some(Asked {
        delete_data: rest.any(|arg| arg == DELETE_DATA),
    })
}

/// What the stop does on a computer, so the order and the choices can be tested without one.
pub trait Computer {
    /// The engine the installation at `root` runs on, when it answers.
    fn engine(&mut self, root: &Path) -> Option<Address>;
    /// AuroBot's containers at `root`, taken down with Compose.
    fn compose_down(&mut self, engine: &Address, root: &Path) -> Result<(), String>;
    /// The backend, stopped with the CLI, when AuroBot created it.
    fn stop_backend(&mut self, engine: &Address, root: &Path) -> Result<(), String>;
    /// The backend deleted with the CLI, when AuroBot created it.
    fn delete_backend(&mut self, engine: &Address, root: &Path) -> Result<(), String>;
    /// The backend's stack that counts as AuroBot's for the installation at `root`. The app also
    /// asks the CLI's own record (`local_eval::own_stack`).
    fn own_stack(&mut self, root: &Path) -> Result<Option<crate::local_eval::StackId>, String> {
        crate::local_eval_state::created_stack(root)
    }
    /// The volumes the installation at `root` provably owns (`stack::leftover_volumes`), with the
    /// stopped containers still holding them, removed. Never a volume of anything else.
    fn remove_volumes(&mut self, engine: &Address, root: &Path) -> Result<(), String>;
    /// The images AuroBot pulled for the installation at `root` and its earlier releases, removed
    /// one reference at a time and never forced. Never an image of anything else.
    fn remove_images(&mut self, engine: &Address, root: &Path) -> Result<(), String>;
    /// The Podman machine `name`: `None` when there is none (or no Podman), else whether it runs.
    fn machine(&mut self, name: &str) -> Result<Option<bool>, String>;
    fn stop_machine(&mut self, name: &str) -> Result<(), String>;
    fn remove_machine(&mut self, name: &str) -> Result<(), String>;
    /// Every container in the machine `name` stopped, taking its port rules with it.
    fn stop_containers(&mut self, name: &str) -> Result<(), String>;
    /// Every one of AuroBot's port rules in the machine `name` removed, when its containers wouldn't stop.
    fn clear_port_rules(&mut self, name: &str) -> Result<(), String>;
    /// AuroBot's files in the installation folder `root`, and its downloads
    /// (`remove_installation`). With `keep_engine`, its `engine` folder and the downloads stay:
    /// WSL may still have the machine whose disk is there.
    fn remove_installation(&mut self, root: &Path, keep_engine: bool) -> Result<(), String>;
    /// The unnamed volumes the installation's containers hold, noted before Compose takes the
    /// containers down (`regular_leftovers::note_anonymous`): afterwards nothing says whose they
    /// were.
    fn note_anonymous_volumes(&mut self, _engine: &Address, _root: &Path) {}
    /// The volumes a move to AuroBot Cloud's stop put on record as the installation's own, removed
    /// once no container mounts them (`regular_leftovers::remove_own_at_stop`): what stays, in
    /// plain words. Nothing by default.
    fn remove_own_storage(&mut self, _engine: &Address, _root: &Path) -> Vec<String> {
        Vec::new()
    }
    /// With no engine answering, what of the installation at `root` is still on it, kept on record
    /// for a later try (`regular_leftovers`), in plain words. Nothing by default.
    fn engine_unreachable(&mut self, _root: &Path) -> Vec<String> {
        Vec::new()
    }
    /// Why AuroBot's machine must stay for the installation at `root`, in plain words: something
    /// in it that isn't to go would go with it (`regular_leftovers::holds_machine`). None by
    /// default.
    fn keeps_machine(&mut self, _root: &Path) -> Option<String> {
        None
    }
    /// AuroBot's machine is gone: what of the installation at `root` was on it went too
    /// (`regular_leftovers::machine_removed`).
    fn machine_removed(&mut self, _root: &Path) {}
    /// The Podman machine `name` started, its engine only, and answering, so what is in it can be
    /// looked at before it goes. Err when it won't. Refused by default.
    fn start_machine(&mut self, name: &str) -> Result<(), String> {
        Err(format!("{name} isn't started here"))
    }
    /// Every volume in the running Podman machine `name`, by name: what would go with it. Err when
    /// it can't be listed. Refused by default.
    fn volumes_in_machine(&mut self, name: &str) -> Result<Vec<String>, String> {
        Err(format!("{name}'s volumes aren't listed here"))
    }
    /// Whether AuroBot's own record says it made its Podman machine (`podman_default::record_path`).
    /// No by default.
    fn made_machine(&mut self) -> bool {
        false
    }
    /// Whether both of the Podman machine `name`'s connections, `name` and `name-root`
    /// (`acquire::connection_for`), reach exactly that machine: its own port, user and key. Err
    /// when that can't be read. Refused by default.
    fn connections_fit(&mut self, name: &str) -> Result<bool, String> {
        Err(format!("{name}'s connections aren't read here"))
    }
    /// Whether AuroBot's files stay when its own machine didn't start to be looked at, so what
    /// AuroBot keeps in it is still there (`FILES_KEPT_MACHINE_UNREAD`). Yes by default; a removal
    /// that decides that itself, in its `remove_installation`, says no.
    fn files_wait_for_machine(&self) -> bool {
        true
    }
    /// Every container in the running Podman machine `name`, running or not, by name, through one
    /// of its connections (`rootful` or not). Err when they can't be listed. Refused by default.
    fn containers_on(&mut self, name: &str, rootful: bool) -> Result<Vec<String>, String> {
        let _ = rootful;
        Err(format!("{name}'s containers aren't listed here"))
    }
    /// The Compose project label (`com.docker.compose.project`) of the container `container` on
    /// that connection: None when it has none. Err when it can't be read. Refused by default.
    fn container_project_on(
        &mut self,
        name: &str,
        rootful: bool,
        container: &str,
    ) -> Result<Option<String>, String> {
        let _ = (name, rootful);
        Err(format!("{container} isn't read here"))
    }
    /// The local cluster label (`k3d.cluster`) of the container `container` on that
    /// connection: None when it has none. Err when it can't be read. Refused by default.
    fn container_cluster_on(
        &mut self,
        name: &str,
        rootful: bool,
        container: &str,
    ) -> Result<Option<String>, String> {
        let _ = (name, rootful);
        Err(format!("{container} isn't read here"))
    }
    /// How the person is told of AuroBot's own machine when it stays: the software AuroBot runs on.
    fn machine_named(&self) -> &'static str {
        MACHINE_NAMED
    }
    /// Every volume in the running Podman machine `name` through one of its connections, by name.
    /// Refused by default.
    fn volumes_on(&mut self, name: &str, rootful: bool) -> Result<Vec<String>, String> {
        let _ = rootful;
        Err(format!("{name}'s volumes aren't listed here"))
    }
    /// The Compose project label of the volume `volume` on that connection, or None. Refused by
    /// default.
    fn volume_project_on(
        &mut self,
        name: &str,
        rootful: bool,
        volume: &str,
    ) -> Result<Option<String>, String> {
        let _ = (name, rootful);
        Err(format!("{volume} isn't read here"))
    }
    /// Whether the volume `volume` on that connection holds nothing, hidden entries included, read
    /// right now: true only for a local volume with no options whose listing succeeded and showed
    /// nothing. Refused by default.
    fn volume_empty_on(&mut self, name: &str, rootful: bool, volume: &str) -> Result<bool, String> {
        let _ = (name, rootful);
        Err(format!("{volume} isn't read here"))
    }
    /// Every image in the running Podman machine `name` through one of its connections
    /// (`acquire::images_on`). Err when they can't be listed. Refused by default.
    fn images_on(
        &mut self,
        name: &str,
        rootful: bool,
    ) -> Result<Vec<crate::acquire::MachineImage>, String> {
        let _ = rootful;
        Err(format!("{name}'s images aren't listed here"))
    }
}

/// Said, after `regular_leftovers::KEPT` and the machine's name, when a volume in AuroBot's own
/// machine that isn't AuroBot's holds files, or can't be read: the machine stays. The volume's
/// name goes to the log only.
pub const UNATTRIBUTED_KEPT: &str = "because it holds files AuroBot didn't create. Look at them \
     with Podman before removing the machine yourself.";

/// How the removal names AuroBot's own machine (`Computer::machine_named`).
const MACHINE_NAMED: &str = "the software AuroBot runs on";

/// Why AuroBot's own machine stays when nothing could be read in it.
const UNCHECKED: &str = "because AuroBot couldn't check what is in it.";

/// Why AuroBot's own machine stays when the software in it couldn't be listed.
const IMAGES_UNCHECKED: &str = "because AuroBot couldn't check the software in it. Choose Remove \
     to try again. If it keeps failing, remove the machine with Podman yourself.";

/// The sentence of `IMAGES_UNCHECKED` said only where Remove can be chosen again.
const CHOOSE_REMOVE_AGAIN: &str = " Choose Remove to try again.";

/// A failed step's line as the uninstaller says it: it can't be run again from there, so nothing
/// in it says to choose Remove again.
pub fn said_by_uninstaller(line: String) -> String {
    line.replace(CHOOSE_REMOVE_AGAIN, "")
}

/// `regular_leftovers::KEPT`, the machine as `named`, and `why`.
fn machine_kept(named: &str, why: &str) -> String {
    format!("{} {named}, {why}", crate::regular_leftovers::KEPT)
}

/// Where AuroBot's own machine stands once `machine_look` asked, for its removal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MachineLook {
    /// Its name is AuroBot's, but neither AuroBot's record nor its connections say it is the one
    /// AuroBot made: it isn't started, stopped or removed.
    NotOwn,
    /// It didn't start, so nothing in it can be read: it stays, stopped again, and so do
    /// AuroBot's files, for the next removal to find it by.
    Unread,
    /// It runs, to be looked at before anything in it that isn't AuroBot's could stop: whether
    /// this removal started it.
    Runs(bool),
}

/// Said when AuroBot's machine isn't told to be the one AuroBot made (`MachineLook::NotOwn`).
const NOT_TOLD_OWN: &str = "because AuroBot has no record of making it.";

/// Said when AuroBot's machine didn't start to be looked at: its files stay too.
pub const FILES_KEPT_MACHINE_UNREAD: &str = "Kept: AuroBot's files, because the software AuroBot \
     runs on didn't start, so what AuroBot keeps in it couldn't be removed. Choose Remove to try again.";

/**
AuroBot's own machine `own` (`running` or not), asked first of every removal (`stop_with`), before
the engine is. It is AuroBot's own by AuroBot's record of making it (`Computer::made_machine`), or,
with no record (a release from before it, or one whose removal took the record with the
installation folder), by its name and both its connections reaching exactly it
(`Computer::connections_fit`); with neither it isn't touched. AuroBot's own, stopped, starts, its
engine only, so AuroBot's containers, cluster and volumes in it are taken down, and what is left in
it read. One that won't start stays, and is stopped again. Also whether it runs now.
*/
fn machine_look(computer: &mut dyn Computer, own: &str, running: bool) -> (bool, MachineLook) {
    if !computer.made_machine() {
        match computer.connections_fit(own) {
            Ok(true) => log::info!(
                "[uninstall] AuroBot has no record of making {own}; its name and both its connections are AuroBot's, so it is removed as AuroBot's own"
            ),
            Ok(false) => {
                log::warn!(
                    "[uninstall] AuroBot has no record of making {own}, and its connections aren't the ones AuroBot makes; it isn't touched"
                );
                return (running, MachineLook::NotOwn);
            }
            Err(error) => {
                log::warn!(
                    "[uninstall] AuroBot has no record of making {own}, and its connections couldn't be read; it isn't touched: {error}"
                );
                return (running, MachineLook::NotOwn);
            }
        }
    }
    if !running {
        match computer.start_machine(own) {
            Ok(()) => {
                log::info!("[uninstall] started {own} to remove AuroBot's parts in it and look at the rest");
                return (true, MachineLook::Runs(true));
            }
            Err(error) => {
                log::warn!("[uninstall] {own} didn't start to be looked at, so it stays: {error}");
                // It may run with an engine that never answered: stopped again below.
                return (true, MachineLook::Unread);
            }
        }
    }
    (true, MachineLook::Runs(false))
}

/**
Why AuroBot's own machine `own`, running, stays, asked once AuroBot's own parts in it went and
before anything else in it stops: every path that removes it asks this (`stop_with`). It goes
only on AuroBot's own record of making it (asked first, `machine_look`), with no container in it
but AuroBot's (by its Compose project, `stack::saved_project`, or its local cluster's label,
`local_eval_state`), and no volume in it with files but AuroBot's (by that project's label, or on
the move's own record, `regular_leftovers::Record::own_at_stop`), and no image in it but AuroBot's
own downloads (`acquire::MachineImage::aurobot_download`), and images with no name only on
AuroBot's record of making the machine (`Computer::made_machine`): there, an image whose tag moved
to a newer download is AuroBot's; on connections that fit alone, it may be a person's build. Each
connection, rootless and rootful, is listed and read on its own. Anything that can't be listed or
read keeps it. None: it may go.
*/
pub fn foreign_in_machine(computer: &mut dyn Computer, root: &Path, own: &str) -> Option<String> {
    let named = computer.machine_named();
    let project = crate::stack::saved_project(root);
    let ours = |label: &Option<String>| label.is_some() && label.as_deref() == project.as_deref();
    // Only a cluster AuroBot created is its own: one it shares, or a record that can't be read,
    // leaves every cluster container the person's.
    let cluster = match computer.own_stack(root) {
        Ok(stack) => stack.map(|stack| stack.as_str().to_owned()),
        Err(error) => {
            log::warn!("[uninstall] which cluster is AuroBot's can't be read: {error}");
            None
        }
    };
    let on_record = crate::regular_leftovers::recorded(root)
        .own_at_stop
        .unwrap_or_default();
    let mut theirs = Vec::new();
    let mut undownloaded = Vec::new();
    let mut nameless = Vec::new();
    // An image with no name is AuroBot's only on its record of making the machine: connections
    // that fit don't say an untagged build in it isn't a person's.
    let made = computer.made_machine();
    let mut with_files = false;
    for rootful in [false, true] {
        let containers = match computer.containers_on(own, rootful) {
            Ok(containers) => containers,
            Err(error) => {
                log::warn!("[uninstall] the containers in {own} couldn't be listed: {error}");
                return Some(machine_kept(named, UNCHECKED));
            }
        };
        for container in containers {
            let label = computer.container_project_on(own, rootful, &container);
            let label = match label {
                Ok(label) if ours(&label) => Ok(true),
                Ok(_) if cluster.is_some() => computer
                    .container_cluster_on(own, rootful, &container)
                    .map(|label| label.is_some() && label == cluster),
                Ok(_) => Ok(false),
                Err(error) => Err(error),
            };
            match label {
                Ok(true) => {
                    log::info!("[uninstall] the container {container} is AuroBot's; it goes")
                }
                Ok(false) => {
                    log::warn!(
                        "[uninstall] the container {container} isn't AuroBot's; {own} stays"
                    );
                    theirs.push(container);
                }
                Err(error) => {
                    log::warn!("[uninstall] {container} couldn't be read, so {own} stays: {error}");
                    theirs.push(container);
                }
            }
        }
        let volumes = match computer.volumes_on(own, rootful) {
            Ok(volumes) => volumes,
            Err(error) => {
                log::warn!("[uninstall] the volumes in {own} couldn't be listed: {error}");
                return Some(machine_kept(named, UNCHECKED));
            }
        };
        for volume in volumes {
            if on_record.contains(&volume) {
                log::info!(
                    "[uninstall] the volume {volume} is on the move's record; it is AuroBot's"
                );
                continue;
            }
            match computer.volume_project_on(own, rootful, &volume) {
                Ok(label) if ours(&label) => {
                    log::info!(
                        "[uninstall] the volume {volume} is AuroBot's; it goes with the machine"
                    );
                    continue;
                }
                Ok(_) => {}
                Err(error) => log::warn!("[uninstall] {volume}'s labels couldn't be read: {error}"),
            }
            match computer.volume_empty_on(own, rootful, &volume) {
                Ok(true) => {
                    log::info!("[uninstall] the volume {volume} is empty; it goes with the machine")
                }
                Ok(false) => {
                    log::warn!("[uninstall] the volume {volume} holds files AuroBot didn't create; it stays");
                    with_files = true;
                }
                Err(error) => {
                    log::warn!(
                        "[uninstall] the volume {volume} couldn't be read, so it stays: {error}"
                    );
                    with_files = true;
                }
            }
        }
        let images = match computer.images_on(own, rootful) {
            Ok(images) => images,
            Err(error) => {
                log::warn!("[uninstall] the images in {own} couldn't be listed: {error}");
                return Some(machine_kept(named, IMAGES_UNCHECKED));
            }
        };
        for image in images {
            let called = image.called();
            // Said once, when both connections have it.
            let keep = |list: &mut Vec<String>| {
                if !list.contains(&called) {
                    list.push(called.clone());
                }
            };
            if image.nameless() && made {
                log::info!(
                    "[uninstall] the image {called} has no name; it goes with the machine AuroBot made"
                );
            } else if image.nameless() {
                log::warn!(
                    "[uninstall] the image {called} has no name, and AuroBot has no record of making {own}; it stays"
                );
                keep(&mut nameless);
            } else if image.aurobot_download() {
                log::info!(
                    "[uninstall] the image {called} is AuroBot's own download; it goes with the machine"
                );
            } else {
                log::warn!("[uninstall] the image {called} isn't AuroBot's download; {own} stays");
                keep(&mut undownloaded);
            }
        }
    }
    if !theirs.is_empty() {
        return Some(machine_kept(
            named,
            &format!("because it holds containers: {}.", theirs.join(", ")),
        ));
    }
    let mut software = Vec::new();
    if !undownloaded.is_empty() {
        software.push(format!(
            "software AuroBot didn't download: {}",
            undownloaded.join(", ")
        ));
    }
    if !nameless.is_empty() {
        software.push(format!("software with no name: {}", nameless.join(", ")));
    }
    if !software.is_empty() {
        return Some(machine_kept(
            named,
            &format!("because it holds {}.", software.join("; and ")),
        ));
    }
    with_files.then(|| machine_kept(named, UNATTRIBUTED_KEPT))
}

/// Said when some of AuroBot's volumes stayed.
pub const DATA_LEFT: &str = "Couldn't remove all of AuroBot's data.";

/// Said when some of AuroBot's images stayed.
pub const SOFTWARE_LEFT: &str = "Couldn't remove all of AuroBot's software.";

/// Said when the data and software on an engine that didn't answer are still there.
pub const ENGINE_DIDNT_ANSWER: &str = "AuroBot couldn't reach Podman or Docker, so AuroBot's \
     software and data there are still on this computer.";

/// Stop what AuroBot runs for the installation at `root`, and with `delete_data` remove it, saying
/// each step to `say` in plain words. Every step is tried, whatever happened to the one before.
/// What failed is returned in plain words too, and the engine's own words go to the log.
pub fn stop_with(
    computer: &mut dyn Computer,
    root: &Path,
    asked: Asked,
    say: &mut dyn FnMut(&str),
) -> Vec<String> {
    log::info!(
        "[uninstall] stopping what AuroBot runs for {}{}",
        root.display(),
        if asked.delete_data {
            ", and deleting its data"
        } else {
            ""
        }
    );
    let mut failures = Vec::new();

    // The one order of every removal (the Windows uninstaller, Settings' Remove and the move's
    // finish, a move's own removal): AuroBot's own machine is asked first, and with the data going,
    // started before the engine is asked, on AuroBot's own record of making it (`machine_look`).
    // Then AuroBot's own parts go, then what is left in the machine is looked at, before anything
    // else in it stops; only then is it stopped and removed, or kept.
    let own = crate::acquire::MACHINE;
    let machine = computer.machine(own);
    let (running, look) = match machine {
        Ok(Some(running)) if asked.delete_data => {
            let (running, look) = machine_look(computer, own, running);
            (running, Some(look))
        }
        Ok(Some(running)) => (running, None),
        _ => (false, None),
    };

    // No engine answering: nothing of AuroBot's runs there to take down.
    match computer.engine(root) {
        Some(engine) => {
            log::info!("[uninstall] on {engine:?}");
            say("Stopping AuroBot.");
            computer.note_anonymous_volumes(&engine, root);
            let down = computer.compose_down(&engine, root);
            note(
                &mut failures,
                "Couldn't stop AuroBot.",
                "compose down",
                down,
            );
            say("Stopping AuroBot's services.");
            let backend = computer.stop_backend(&engine, root);
            note(
                &mut failures,
                "Couldn't stop AuroBot's services.",
                "the backend's stop",
                backend,
            );
            if asked.delete_data {
                say("Removing AuroBot's services.");
                let deleted = computer.delete_backend(&engine, root);
                note(
                    &mut failures,
                    "Couldn't remove AuroBot's services.",
                    "the backend's delete",
                    deleted,
                );
                // On an engine that isn't AuroBot's own machine (Docker Desktop, or a Podman
                // machine of the person's), the data and the software stayed there after the
                // containers went: nothing removes a volume or an image by itself. In AuroBot's
                // machine they go with the machine too, and asking first changes nothing.
                say("Removing AuroBot's data.");
                let volumes = computer.remove_volumes(&engine, root);
                note(
                    &mut failures,
                    DATA_LEFT,
                    "removing the installation's volumes",
                    volumes,
                );
                say("Removing AuroBot's software.");
                let images = computer.remove_images(&engine, root);
                note(
                    &mut failures,
                    SOFTWARE_LEFT,
                    "removing the installation's images",
                    images,
                );
            }
        }
        None => {
            log::info!("[uninstall] no engine answers for this installation");
            if asked.delete_data {
                failures.extend(computer.engine_unreachable(root));
            }
        }
    }

    // Whether AuroBot's machine is gone, so nothing in WSL uses the disk in `<install>\engine`.
    let mut machine_gone = false;
    match machine {
        Ok(Some(_)) => {
            // What stays, decided before anything in it but AuroBot's own parts stopped: a
            // container of the person's started with `--rm` takes its unnamed volumes with it when
            // it stops.
            let named = computer.machine_named();
            let kept: Vec<String> = match look {
                None => Vec::new(),
                Some(MachineLook::NotOwn) => vec![machine_kept(named, NOT_TOLD_OWN)],
                Some(MachineLook::Unread) => vec![machine_kept(named, UNCHECKED)],
                Some(MachineLook::Runs(_)) => {
                    let mut kept: Vec<String> = computer.keeps_machine(root).into_iter().collect();
                    let looked = foreign_in_machine(computer, root, own);
                    kept.extend(looked.filter(|why| !kept.contains(why)));
                    kept
                }
            };
            // Before the machine goes, its containers stop, and their port rules go with them. In
            // WSL's shared network namespace they would outlive the machine, ahead of the next
            // AuroBot's rules for the same ports (box I: the backend wouldn't stop, its cluster's
            // rules stayed, and the next install failed at "Opening AuroBot"). If they won't stop,
            // AuroBot's rules are removed instead, while the machine can still be reached. Only
            // for a machine that goes: nothing in it is anyone else's then.
            if asked.delete_data && running && kept.is_empty() {
                match computer.stop_containers(own) {
                    Ok(()) => log::info!("[uninstall] stopped every container in {own}"),
                    Err(error) => {
                        log::warn!(
                            "[uninstall] podman stop --all in {own} failed ({error}); removing its port rules instead"
                        );
                        if let Err(error) = computer.clear_port_rules(own) {
                            log::warn!("[uninstall] could not remove {own}'s port rules: {error}");
                        }
                    }
                }
            }
            // Stopped: with nothing taken out of it (no data going), on its way out, or after a
            // start that may have left it half up. One that stays as it was found stays so: not
            // AuroBot's own, or kept for what else is in it, running before this removal.
            let stops = match look {
                None | Some(MachineLook::Unread) => true,
                Some(MachineLook::NotOwn) => false,
                Some(MachineLook::Runs(started)) => kept.is_empty() || started,
            };
            if running && !stops {
                log::info!("[uninstall] {own} stays running, as it was found");
            }
            if running && stops {
                say("Stopping the software AuroBot runs on.");
                let stopped = computer.stop_machine(own);
                note(
                    &mut failures,
                    "Couldn't stop the software AuroBot runs on.",
                    &format!("podman machine stop {own}"),
                    stopped,
                );
            }
            if !kept.is_empty() {
                log::warn!("[uninstall] {own} stays: something in it isn't to go");
                failures.extend(kept);
            } else if asked.delete_data {
                say("Removing the software AuroBot runs on.");
                let removed = computer.remove_machine(own);
                machine_gone = removed.is_ok();
                note(
                    &mut failures,
                    "Couldn't remove the software AuroBot runs on.",
                    &format!("podman machine rm {own}"),
                    removed,
                );
            }
        }
        Ok(None) => {
            log::info!("[uninstall] no Podman machine named {own}");
            machine_gone = true;
        }
        Err(error) => note(
            &mut failures,
            "Couldn't check the software AuroBot runs on.",
            "podman machine list",
            Err(error),
        ),
    }

    if machine_gone && asked.delete_data {
        computer.machine_removed(root);
    }

    // Last, once nothing of AuroBot's runs from it. Not when its machine didn't start: what
    // AuroBot keeps in it is still there, and the files are how the next removal finds it.
    if asked.delete_data && look == Some(MachineLook::Unread) && computer.files_wait_for_machine() {
        log::warn!("[uninstall] {own} didn't start, so AuroBot's files stay for the next removal");
        failures.push(FILES_KEPT_MACHINE_UNREAD.to_owned());
    } else if asked.delete_data {
        say("Removing AuroBot's files.");
        if !machine_gone {
            log::warn!(
                "[uninstall] {own} was not removed, so its engine folder and the downloads stay"
            );
        }
        let removed = computer.remove_installation(root, !machine_gone);
        note(
            &mut failures,
            "Couldn't remove all of AuroBot's files.",
            "removing the installation's files",
            removed,
        );
    }
    failures
}

/// A failed step: the person's line, and the engine's own words in the log. The uninstaller adds
/// that it goes on anyway (`UNINSTALLING_ANYWAY`); the move to AuroBot Cloud shows the line as is.
fn note(failures: &mut Vec<String>, sentence: &str, step: &str, result: Result<(), String>) {
    match result {
        Ok(()) => log::info!("[uninstall] {step}: done"),
        Err(error) => {
            log::warn!("[uninstall] {step} failed: {error}");
            failures.push(sentence.to_owned());
        }
    }
}

/// What the uninstaller says after each failed step's line: it goes on either way.
pub const UNINSTALLING_ANYWAY: &str = "Uninstalling anyway.";

/**
Everything of AuroBot's in the installation folder `root` that `remove_installation` removes, and
its downloads in the home folder `home`: what the move to AuroBot Cloud measures before and after,
to say how much space it freed. Nothing when `root` holds no installation AuroBot recorded.
*/
pub fn installation_parts(root: &Path, home: Option<&Path>) -> Vec<std::path::PathBuf> {
    let mut parts = Vec::new();
    let native = native(root);
    if native || on_aurobots_record(root) {
        if let Ok(entries) = std::fs::read_dir(root) {
            for entry in entries.flatten() {
                if native || aurobots(&entry.file_name().to_string_lossy()) {
                    parts.push(entry.path());
                }
            }
        }
    }
    if let Some(home) = home {
        let downloads = crate::acquire::download_dir(&crate::stack::default_root_in(home));
        if !parts.iter().any(|part| downloads.starts_with(part)) {
            parts.push(downloads);
        }
    }
    parts.sort();
    parts
}

/// Whether AuroBot recorded the folder `root` as an installation: a record only it writes there
/// (`RECORDS`), or one of what a removal of it left (`regular_leftovers`).
fn on_aurobots_record(root: &Path) -> bool {
    RECORDS.iter().any(|record| root.join(record).exists())
        || crate::regular_leftovers::on_record(root)
}

/// Only AuroBot writes these, so a folder with one of them is an AuroBot installation.
const RECORDS: [&str; 4] = [
    ".aurobot-deployment",
    crate::preparation::FILE,
    crate::preparation::ENGINE,
    crate::regular_leftovers::FILE,
];

/// The rule the backend's tool adds to the `.gitignore` of the folder it sets up, for the record of
/// that folder's stack it keeps there (`.copilotkit`, among `OWN`).
const CLI_STACK_RULE: &str = ".copilotkit/local.json";

/**
Whether the file `name` in an installation folder, holding `text`, is one AuroBot wrote there,
unchanged: the install token's mark (`install_token::MARK`), exactly as written, and the backend's
tool's `.gitignore`, whose every rule is about `.env` files or is exactly `CLI_STACK_RULE`. A file of
either name that says anything else is the person's, and stays.
*/
fn written_unchanged(name: &str, text: Option<&str>) -> bool {
    match (name, text) {
        (crate::install_token::MARK, Some(text)) => text == crate::install_token::MARK_TEXT,
        (".gitignore", Some(text)) => {
            let mut rules = text
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .peekable();
            rules.peek().is_some()
                && rules.all(|rule| {
                    rule.starts_with(".env") || rule.starts_with("!.env") || rule == CLI_STACK_RULE
                })
        }
        _ => false,
    }
}

/// The record of a native Self-Contained installation (`native_lifecycle`). Its folder is AuroBot's
/// alone: native refuses a folder that already holds anything else (`NativeHost::root`).
pub const NATIVE_RECORD: &str = ".aurobot-native-vnext.json";

/// Whether `root` is a native installation: its record is a file there, not a link.
fn native(root: &Path) -> bool {
    std::fs::symlink_metadata(root.join(NATIVE_RECORD)).is_ok_and(|found| found.is_file())
}

/// The installation's own files besides `upgrade::KEPT` and every `.aurobot…` record: its settings
/// and keys (the copy with routines held off among them), the move's record of the Platform it
/// stopped, the backend's tool's project and the sign-in store the containers keep there, the log of
/// processes an older version ran, the engine tools AuroBot downloaded, and `engine`, where Windows
/// keeps AuroBot's Podman machine disk. `stop_with` removes the machine first, and that deletes the
/// disk, but Podman can leave the folders around it.
const OWN: [&str; 10] = [
    ".env",
    ROUTINES_OFF_SETTINGS,
    crate::scv1_export::PAUSED_SETTINGS,
    crate::platform_writers::RECORD,
    ".secrets",
    ".copilotkit",
    ".langchain",
    ".logs",
    "aurobot-engine",
    ENGINE,
];

/// Regular's server settings while its routines are held off: a full copy of `.env`, with its
/// secrets, written by each start of an AuroBot kept after its move to AuroBot Cloud.
pub const ROUTINES_OFF_SETTINGS: &str = ".env.routines-off";

/// The folder in an installation where Windows keeps AuroBot's Podman machine disk.
const ENGINE: &str = "engine";

/// AuroBot's downloads folder (`acquire::download_dir`), in the default installation folder.
const DOWNLOADS: &str = "aurobot-engine";

/// Whether the entry `name` in an installation folder is AuroBot's own.
fn aurobots(name: &str) -> bool {
    crate::upgrade::KEPT.contains(&name)
        || OWN.contains(&name)
        || name.starts_with(".aurobot")
        || name.starts_with(".env.aurobot")
}

/**
AuroBot's files in the installation folder `root` (`remove_installation_files`), and unless
`keep_engine`, AuroBot's downloads in the home folder `home` (`remove_downloads`).

The downloads are not in the installation folder: they are always in `aurobot-engine` in the default
one, `~\AuroBot` (`acquire::download_dir` of `stack::default_root`), whichever folder AuroBot was
installed in. Removing only the installation folder left them, about 128 MB on a Windows box, after
"Delete the application data". They stay with the machine (`keep_engine`): the record of the
person's own default Podman connection, which removing the machine puts back, is kept there.
*/
pub fn remove_installation(
    root: &Path,
    home: Option<&Path>,
    keep_engine: bool,
) -> Result<(), String> {
    let installation = remove_installation_files(root, home, keep_engine);
    let downloads = match home {
        Some(home) if !keep_engine => remove_downloads(home),
        _ => Ok(()),
    };
    match (installation, downloads) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(error), Ok(())) | (Ok(()), Err(error)) => Err(error),
        (Err(installation), Err(downloads)) => Err(format!("{installation}; {downloads}")),
    }
}

/**
A native Self-Contained installation at `root` removed whole, with its folder: the database, logs,
keys and stored files (`remove_installation_files`, which keeps its refusals of the home folder and
above). Refused, with nothing removed, when `root` holds no native record. Regular's downloads in
`home` stay: they are not native's.
*/
pub fn remove_native_installation(root: &Path, home: Option<&Path>) -> Result<(), String> {
    if !native(root) {
        return Err(format!(
            "{} holds no native AuroBot installation",
            root.display()
        ));
    }
    remove_installation_files(root, home, false)
}

/**
What is left of the installation folder `root` once a removal's leftovers are done
(`regular_leftovers::settle`): AuroBot's files, and the folder when nothing else is in it. The
engine folder and the downloads are not looked at.
*/
pub fn remove_installation_folder(root: &Path, home: Option<&Path>) -> Result<(), String> {
    remove_installation_files(root, home, true)
}

/**
AuroBot's download folder, `aurobot-engine` in the default installation folder in `home`, removed:
the engine installers, the tools and the machine image AuroBot downloaded. Then that installation
folder too, only when nothing at all is left in it. Nothing else in `home` is touched. A link is
removed as a link, never followed.
*/
fn remove_downloads(home: &Path) -> Result<(), String> {
    let folder = crate::stack::default_root_in(home);
    let downloads = crate::acquire::download_dir(&folder);
    match std::fs::symlink_metadata(&downloads) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("{}: {error}", downloads.display())),
        Ok(found) => {
            let removed = if found.file_type().is_symlink() {
                // A link to a folder is a directory entry on Windows, a file elsewhere.
                std::fs::remove_file(&downloads).or_else(|_| std::fs::remove_dir(&downloads))
            } else if found.is_dir() {
                std::fs::remove_dir_all(&downloads)
            } else {
                std::fs::remove_file(&downloads)
            };
            removed.map_err(|error| format!("{}: {error}", downloads.display()))?;
            log::info!("[uninstall] removed {}", downloads.display());
        }
    }
    // Fails, and changes nothing, when anything is left in it.
    if std::fs::remove_dir(&folder).is_ok() {
        log::info!("[uninstall] removed {}, which was empty", folder.display());
    }
    Ok(())
}

/**
AuroBot's files in the installation folder `root`, removed, then the folder itself once nothing else
is left in it: what a new installation would otherwise find and take for its own.

Only a folder AuroBot recorded as an installation, by a record only it writes (`RECORDS`), and never
the home folder `home`, a folder above it or the root of a drive. Inside it only AuroBot's own entries
go (`aurobots`): a file of the person's stays, and with it the folder. The backend's tool also leaves
a `.gitignore` in the folder it runs in, which goes only when nothing but it is left. Links are
removed as links, never followed.
*/
fn remove_installation_files(
    root: &Path,
    home: Option<&Path>,
    keep_engine: bool,
) -> Result<(), String> {
    if !root.is_absolute() || root.parent().is_none() {
        return Err(format!("{} is not a folder AuroBot made", root.display()));
    }
    if let Some(home) = home {
        if root == home || home.starts_with(root) {
            return Err(format!("{} is the home folder or above it", root.display()));
        }
    }
    let native = native(root);
    // The id of an AuroBot kept after its move to AuroBot Cloud is AuroBot's too, and goes last: a
    // removal cut short after the records went is finished by the next one.
    let holds_kept_id =
        std::fs::symlink_metadata(root.join(crate::move_waiting::KEPT_ID_FILE)).is_ok();
    if !native && !holds_kept_id && !on_aurobots_record(root) {
        log::info!(
            "[uninstall] {} holds no AuroBot installation; nothing removed",
            root.display()
        );
        return Ok(());
    }
    // The Computer's run folders a crash left go with a native installation (never one in use, a
    // link, or anything not named exactly as one).
    if native {
        if let Some(parent) = crate::native_dirs::run_folder_parent() {
            crate::native_dirs::remove_leftover_run_folders(&parent);
        }
    }
    let entries = |root: &Path| -> Result<Vec<std::fs::DirEntry>, String> {
        std::fs::read_dir(root)
            .and_then(|entries| entries.collect())
            .map_err(|error| format!("{}: {error}", root.display()))
    };
    let remove = |entry: &std::fs::DirEntry| -> Result<(), String> {
        let path = entry.path();
        let directory = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
        let removed = if directory {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        removed.map_err(|error| format!("{}: {error}", path.display()))
    };
    let mut failed = Vec::new();
    let mut record = None;
    let mut kept_id = None;
    // What a removal left for a later try stays on record, with the engine it is on, until done.
    let leftovers_due = crate::regular_leftovers::kept_for_later(root);
    for entry in entries(root)? {
        let name = entry.file_name().to_string_lossy().into_owned();
        // In the default folder the downloads are here too (`acquire::download_dir`): they stay
        // with the machine, with the record of the person's default Podman connection in them.
        if keep_engine && (name == ENGINE || name == DOWNLOADS) {
            continue;
        }
        if leftovers_due
            && (name == crate::regular_leftovers::FILE || name == crate::preparation::ENGINE)
        {
            continue;
        }
        if name == crate::install_token::MARK
            && entry.file_type().is_ok_and(|kind| kind.is_file())
            && written_unchanged(&name, std::fs::read_to_string(entry.path()).ok().as_deref())
        {
            if let Err(error) = remove(&entry) {
                failed.push(error);
            }
            continue;
        }
        // The native record goes last, and only once everything else went: a folder left with
        // data and no record is one native refuses to use again.
        if native && name == NATIVE_RECORD {
            record = Some(entry);
            continue;
        }
        // The id of an AuroBot kept after its move to AuroBot Cloud goes after everything else:
        // while any of it is left, the id still tells it is that AuroBot, held and removable.
        if name == crate::move_waiting::KEPT_ID_FILE {
            kept_id = Some(entry);
            continue;
        }
        // A native installation's folder holds nothing but AuroBot's: its database, logs and keys.
        if native || aurobots(&name) {
            if let Err(error) = remove(&entry) {
                failed.push(error);
            }
        }
    }
    // Nothing for a later try, and nothing failed: the record of what was left goes too.
    if failed.is_empty() && !leftovers_due {
        crate::regular_leftovers::forget_record(root);
    }
    // Only once nothing of AuroBot's is left: none failed, and none kept for a later try.
    if let Some(kept_id) = kept_id.filter(|_| failed.is_empty() && !leftovers_due) {
        if let Err(error) = remove(&kept_id) {
            failed.push(error);
        }
    }
    // The native record after the kept id: while the id stays, a later removal still finds a
    // native installation to finish.
    if let Some(record) = record.filter(|_| failed.is_empty()) {
        if let Err(error) = remove(&record) {
            failed.push(error);
        }
    }
    let left = entries(root)?;
    let cli_gitignore = |entry: &std::fs::DirEntry| {
        entry.file_name() == ".gitignore"
            && entry.file_type().is_ok_and(|kind| kind.is_file())
            && written_unchanged(
                ".gitignore",
                std::fs::read_to_string(entry.path()).ok().as_deref(),
            )
    };
    if left.iter().all(cli_gitignore) {
        for entry in &left {
            if let Err(error) = remove(entry) {
                failed.push(error);
            }
        }
        if let Err(error) = std::fs::remove_dir(root) {
            failed.push(format!("{}: {error}", root.display()));
        }
    } else {
        log::info!(
            "[uninstall] {} keeps files that are not AuroBot's",
            root.display()
        );
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Engine;

    /// A computer that records what was asked of it.
    #[derive(Default)]
    struct Recorded {
        engine: Option<Address>,
        machine: Option<bool>,
        failing: Vec<&'static str>,
        calls: Vec<String>,
        /// AuroBot's own record of making its machine.
        made: bool,
        /// Whether both of the machine's connections reach exactly it (None: not read).
        fits: Option<Result<bool, String>>,
        /// Containers in the machine that aren't AuroBot's, by connection (true: rootful).
        theirs: Vec<(bool, &'static str)>,
        /// Volumes in the machine that aren't AuroBot's, by connection, and whether each is empty.
        strays: Vec<(bool, &'static str, Result<bool, String>)>,
        /// Its engine answers only while the machine runs, as AuroBot's own machine's does.
        engine_with_machine: bool,
        /// Containers of the installation's local cluster (`k3d.cluster`, `local-abc`), by
        /// connection: gone with the cluster's delete.
        cluster: Vec<(bool, &'static str)>,
        /// Containers that aren't AuroBot's started with `--rm`, by connection: gone once stopped.
        removed_when_stopped: Vec<(bool, &'static str)>,
        /// Images in the machine, by connection.
        images: Vec<(bool, crate::acquire::MachineImage)>,
        /// Its images can't be listed.
        images_unread: bool,
    }

    impl Recorded {
        fn with_machine(running: bool) -> Self {
            Self {
                engine: Some(Address::new(
                    Engine::Podman,
                    Some(format!("{}-root", crate::acquire::MACHINE)),
                )),
                machine: Some(running),
                made: true,
                ..Self::default()
            }
        }

        fn result(&mut self, call: String) -> Result<(), String> {
            let failed = self.failing.iter().any(|name| call.starts_with(name));
            self.calls.push(call.clone());
            if failed {
                Err(format!("{call} failed"))
            } else {
                Ok(())
            }
        }
    }

    impl Computer for Recorded {
        fn engine(&mut self, root: &Path) -> Option<Address> {
            self.calls.push(format!("engine {}", root.display()));
            if self.engine_with_machine && self.machine != Some(true) {
                return None;
            }
            self.engine.clone()
        }
        fn compose_down(&mut self, _engine: &Address, root: &Path) -> Result<(), String> {
            self.result(format!("compose down {}", root.display()))
        }
        fn stop_backend(&mut self, _engine: &Address, root: &Path) -> Result<(), String> {
            self.result(format!("stop backend {}", root.display()))
        }
        fn delete_backend(&mut self, _engine: &Address, root: &Path) -> Result<(), String> {
            let deleted = self.result(format!("delete backend {}", root.display()));
            if deleted.is_ok() {
                self.cluster.clear();
            }
            deleted
        }
        fn remove_volumes(&mut self, _engine: &Address, root: &Path) -> Result<(), String> {
            self.result(format!("remove volumes {}", root.display()))
        }
        fn remove_images(&mut self, _engine: &Address, root: &Path) -> Result<(), String> {
            self.result(format!("remove images {}", root.display()))
        }
        fn machine(&mut self, name: &str) -> Result<Option<bool>, String> {
            self.result(format!("machine {name}"))?;
            Ok(self.machine)
        }
        fn stop_machine(&mut self, name: &str) -> Result<(), String> {
            let stopped = self.result(format!("stop machine {name}"));
            if stopped.is_ok() && self.machine.is_some() {
                self.machine = Some(false);
                self.removed_when_stopped.clear();
            }
            stopped
        }
        fn remove_machine(&mut self, name: &str) -> Result<(), String> {
            self.result(format!("remove machine {name}"))
        }
        fn stop_containers(&mut self, name: &str) -> Result<(), String> {
            let stopped = self.result(format!("stop containers {name}"));
            self.removed_when_stopped.clear();
            stopped
        }
        fn clear_port_rules(&mut self, name: &str) -> Result<(), String> {
            self.result(format!("clear port rules {name}"))
        }
        fn remove_installation(&mut self, root: &Path, keep_engine: bool) -> Result<(), String> {
            let keeping = if keep_engine { " keeping engine" } else { "" };
            self.result(format!("remove installation {}{keeping}", root.display()))
        }
        fn made_machine(&mut self) -> bool {
            self.made
        }
        fn connections_fit(&mut self, _name: &str) -> Result<bool, String> {
            self.fits
                .clone()
                .unwrap_or_else(|| Err("not listed".to_owned()))
        }
        fn start_machine(&mut self, name: &str) -> Result<(), String> {
            let started = self.result(format!("start machine {name}"));
            if started.is_ok() && self.machine.is_some() {
                self.machine = Some(true);
            }
            started
        }
        fn containers_on(&mut self, _name: &str, rootful: bool) -> Result<Vec<String>, String> {
            Ok(self
                .theirs
                .iter()
                .chain(&self.cluster)
                .chain(&self.removed_when_stopped)
                .filter(|(on, _)| *on == rootful)
                .map(|(_, name)| (*name).to_owned())
                .collect())
        }
        fn container_project_on(
            &mut self,
            _name: &str,
            _rootful: bool,
            _container: &str,
        ) -> Result<Option<String>, String> {
            Ok(None)
        }
        fn container_cluster_on(
            &mut self,
            _name: &str,
            rootful: bool,
            container: &str,
        ) -> Result<Option<String>, String> {
            Ok(self
                .cluster
                .iter()
                .any(|(on, name)| *on == rootful && *name == container)
                .then(|| "local-abc".to_owned()))
        }
        fn volumes_on(&mut self, _name: &str, rootful: bool) -> Result<Vec<String>, String> {
            Ok(self
                .strays
                .iter()
                .filter(|(on, _, _)| *on == rootful)
                .map(|(_, name, _)| (*name).to_owned())
                .collect())
        }
        fn volume_project_on(
            &mut self,
            _name: &str,
            _rootful: bool,
            _volume: &str,
        ) -> Result<Option<String>, String> {
            Ok(None)
        }
        fn volume_empty_on(
            &mut self,
            _name: &str,
            rootful: bool,
            volume: &str,
        ) -> Result<bool, String> {
            self.strays
                .iter()
                .find(|(on, name, _)| *on == rootful && *name == volume)
                .map_or(Ok(true), |(_, _, empty)| empty.clone())
        }
        fn images_on(
            &mut self,
            _name: &str,
            rootful: bool,
        ) -> Result<Vec<crate::acquire::MachineImage>, String> {
            if self.images_unread {
                return Err("the images couldn't be listed".to_owned());
            }
            Ok(self
                .images
                .iter()
                .filter(|(on, _)| *on == rootful)
                .map(|(_, image)| image.clone())
                .collect())
        }
    }

    /// The images released Regular 1.4.2 left in AuroBot's machine on a Mac, as podman listed them.
    fn regular_images_seen_on_a_mac() -> Vec<crate::acquire::MachineImage> {
        serde_json::from_str(include_str!(
            "../test-fixtures/move/regular-1.4.2-images-mac.json"
        ))
        .unwrap()
    }

    /**
    A machine named aurobot with no record of AuroBot making it, whose connections are the ones
    AuroBot makes, may still be a person's: an image with no name in it, such as an untagged build
    of theirs, keeps it, said as software with no name.
    */
    #[test]
    fn with_no_record_of_making_the_machine_an_image_with_no_name_keeps_it() {
        let mut computer = Recorded::with_machine(true);
        computer.made = false;
        computer.fits = Some(Ok(true));
        computer.images = vec![(
            true,
            crate::acquire::MachineImage {
                id: "b3".repeat(32),
                ..Default::default()
            },
        )];
        let (_, failures) = run(&mut computer, DELETE);
        println!("{:?}\n{failures:?}", computer.calls);
        assert!(
            !computer
                .calls
                .iter()
                .any(|call| call == "remove machine aurobot"),
            "{:?}",
            computer.calls
        );
        assert_eq!(
            failures,
            vec![
                "Kept: the software AuroBot runs on, because it holds software with no name: \
                 b3b3b3b3b3b3."
                    .to_owned()
            ]
        );
    }

    /**
    Removing with the data, AuroBot's own machine, on AuroBot's record of making it, keeps an image
    with any name in a repository AuroBot doesn't download from: a person's, built through Docker's
    API or loaded, so it never goes silently with the machine. AuroBot's own downloads go with it,
    and so does an image with no name at all (a build step's, or one whose tag moved to a newer
    download), so an ordinary tag move never keeps AuroBot's own machine. Images that can't be
    listed keep it.
    */
    #[test]
    fn a_persons_image_keeps_aurobots_recorded_machine_and_a_nameless_one_goes() {
        let removed = |computer: &Recorded| {
            computer
                .calls
                .iter()
                .any(|call| call == "remove machine aurobot")
        };
        let image = |id: u32, tags: &[&str], digests: &[&str]| crate::acquire::MachineImage {
            id: format!("{id:064x}"),
            tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
            digests: digests
                .iter()
                .map(|digest| format!("{digest}@sha256:{:064x}", id + 1))
                .collect(),
        };
        let on_both = |images: Vec<crate::acquire::MachineImage>| {
            images
                .into_iter()
                .flat_map(|image| [(false, image.clone()), (true, image)])
                .collect::<Vec<_>>()
        };
        let mut persons = Recorded::with_machine(true);
        persons.images = on_both(
            [
                regular_images_seen_on_a_mac(),
                vec![image(
                    0xd1,
                    &["docker.io/library/my-app:latest"],
                    &["docker.io/library/my-app"],
                )],
            ]
            .concat(),
        );
        let (_, persons_failures) = run(&mut persons, DELETE);
        let mut own = Recorded::with_machine(true);
        own.images = on_both(
            [
                regular_images_seen_on_a_mac(),
                vec![
                    image(0xe1, &[], &[]),
                    image(
                        0xe3,
                        &["downloads.copilotkit.ai/copilotkit/aurobot-server:sha256-1"],
                        &["downloads.copilotkit.ai/copilotkit/aurobot-server"],
                    ),
                ],
            ]
            .concat(),
        );
        let (_, own_failures) = run(&mut own, DELETE);
        let mut unread = Recorded::with_machine(true);
        unread.images_unread = true;
        let (_, unread_failures) = run(&mut unread, DELETE);
        println!(
            "persons {:?} {persons_failures:?}\nown {:?} {own_failures:?}\nunread {:?} \
             {unread_failures:?}",
            persons.calls, own.calls, unread.calls
        );
        assert!(!removed(&persons), "{:?}", persons.calls);
        assert_eq!(
            persons_failures,
            vec![
                "Kept: the software AuroBot runs on, because it holds software AuroBot didn't \
                 download: docker.io/library/my-app:latest."
                    .to_owned()
            ]
        );
        assert!(removed(&own), "{:?}", own.calls);
        assert!(own_failures.is_empty(), "{own_failures:?}");
        assert!(!removed(&unread), "{:?}", unread.calls);
        assert_eq!(
            unread_failures,
            vec![format!(
                "Kept: the software AuroBot runs on, {IMAGES_UNCHECKED}"
            )]
        );
    }

    /**
    The Windows uninstaller, deleting the data, removes AuroBot's own machine only on AuroBot's own
    record of making it, started first when it is stopped, and with nothing in it that isn't
    AuroBot's: a person's container on either connection, or a volume with files on the rootful
    one, keeps it. With no record, and connections that don't say it is AuroBot's, it stays, and
    AuroBot's own services, data and software still go.
    */
    #[test]
    fn the_uninstaller_looks_in_a_stopped_machine_and_keeps_it_with_anything_not_aurobots() {
        let removed = |computer: &Recorded| {
            computer
                .calls
                .iter()
                .any(|call| call == "remove machine aurobot")
        };
        let mut clean = Recorded::with_machine(false);
        clean.strays = vec![(true, "empty-cache", Ok(true))];
        let (_, clean_failures) = run(&mut clean, DELETE);
        let mut container = Recorded::with_machine(false);
        container.theirs = vec![(true, "my-db")];
        let (_, container_failures) = run(&mut container, DELETE);
        let mut files = Recorded::with_machine(false);
        files.strays = vec![(false, "photos", Ok(true)), (true, "photos", Ok(false))];
        let (_, files_failures) = run(&mut files, DELETE);
        let mut unrecorded = Recorded::with_machine(true);
        unrecorded.made = false;
        let (_, unrecorded_failures) = run(&mut unrecorded, DELETE);
        println!(
            "clean {:?} {clean_failures:?}\ncontainer {:?} {container_failures:?}\nfiles {:?} \
             {files_failures:?}\nunrecorded {:?} {unrecorded_failures:?}",
            clean.calls, container.calls, files.calls, unrecorded.calls
        );
        assert!(clean
            .calls
            .iter()
            .any(|call| call == "start machine aurobot"));
        assert!(removed(&clean), "{:?}", clean.calls);
        assert!(clean_failures.is_empty(), "{clean_failures:?}");
        assert!(!removed(&container), "{:?}", container.calls);
        assert!(container_failures.iter().any(|line| line.contains("my-db")));
        assert!(!removed(&files), "{:?}", files.calls);
        assert!(files_failures
            .iter()
            .any(|line| line.contains(UNATTRIBUTED_KEPT)));
        assert!(!removed(&unrecorded), "{:?}", unrecorded.calls);
        assert!(unrecorded_failures
            .iter()
            .any(|line| line.contains("no record of making it")));
        for call in [
            "compose down /home/a/AuroBot",
            "remove volumes /home/a/AuroBot",
            "remove images /home/a/AuroBot",
        ] {
            assert!(unrecorded.calls.iter().any(|done| done == call), "{call}");
        }
    }

    /// An installation folder whose record has the local cluster AuroBot created, `local-abc`.
    fn with_cluster_root(name: &str) -> std::path::PathBuf {
        with_cluster_root_owned(name, crate::local_eval_state::Ownership::Created)
    }

    /// An installation folder whose record has the local cluster `local-abc`, `owned` as it says.
    fn with_cluster_root_owned(
        name: &str,
        owned: crate::local_eval_state::Ownership,
    ) -> std::path::PathBuf {
        let root = crate::test_support::temp_root(name).join("AuroBot");
        std::fs::create_dir_all(&root).unwrap();
        crate::local_eval_state::begin(
            &root,
            &crate::local_eval::StackId::parse("local-abc").unwrap(),
            owned,
            &"a".repeat(64),
        )
        .unwrap();
        root
    }

    /// A cluster AuroBot only shares isn't AuroBot's: its containers keep the machine.
    #[test]
    fn a_shared_clusters_containers_keep_the_machine() {
        let root = with_cluster_root_owned(
            "uninstall-shared-cluster",
            crate::local_eval_state::Ownership::Shared,
        );
        let mut computer = Recorded::with_machine(true);
        computer.failing = vec!["delete backend"];
        computer.cluster = vec![(true, "k3d-local-abc-server-0")];
        let failures = stop_with(&mut computer, &root, DELETE, &mut |_| {});
        println!("{:?}\n{failures:?}", computer.calls);
        let _ = std::fs::remove_dir_all(root.parent().unwrap());
        assert!(
            !computer
                .calls
                .iter()
                .any(|call| call == "remove machine aurobot"),
            "{:?}",
            computer.calls
        );
        assert!(failures
            .iter()
            .any(|line| line.contains("k3d-local-abc-server-0")));
    }

    /**
    A machine that won't start to be looked at keeps what AuroBot has in it, and so AuroBot's files
    stay too: they are how the next removal finds it. It is stopped again, as the start may have
    left it half up.
    */
    #[test]
    fn a_machine_that_wont_start_keeps_aurobots_files() {
        let mut computer = Recorded::with_machine(false);
        computer.failing = vec!["start machine"];
        let (_, failures) = run(&mut computer, DELETE);
        println!("{:?}\n{failures:?}", computer.calls);
        assert!(
            !computer
                .calls
                .iter()
                .any(|call| call.starts_with("remove installation")),
            "{:?}",
            computer.calls
        );
        assert!(computer
            .calls
            .iter()
            .any(|call| call == "stop machine aurobot"));
        assert!(failures.iter().any(|line| line.contains("AuroBot's files")));
    }

    /**
    A machine kept for what else is in it stays as it was found: running, when it ran before the
    removal; stopped again, when the removal started it.
    */
    #[test]
    fn a_kept_machine_stays_as_it_was_found() {
        let mut was_running = Recorded::with_machine(true);
        was_running.theirs = vec![(true, "my-db")];
        run(&mut was_running, DELETE);
        let mut was_stopped = Recorded::with_machine(false);
        was_stopped.theirs = vec![(true, "my-db")];
        run(&mut was_stopped, DELETE);
        println!(
            "running {:?}\nstopped {:?}",
            was_running.calls, was_stopped.calls
        );
        let stopped = |computer: &Recorded| {
            computer
                .calls
                .iter()
                .any(|call| call == "stop machine aurobot")
        };
        assert!(!stopped(&was_running), "{:?}", was_running.calls);
        assert!(stopped(&was_stopped), "{:?}", was_stopped.calls);
    }

    /**
    Every removal starts AuroBot's own stopped machine before it asks for the engine, so AuroBot's
    containers, its cluster and its volumes in it are taken down: its engine answers only while it
    runs. The cluster's own containers are AuroBot's, and the machine goes with nothing else in it.
    */
    #[test]
    fn a_stopped_machine_starts_before_anything_of_aurobots_in_it_is_taken_down() {
        let root = with_cluster_root("uninstall-start-first");
        let mut computer = Recorded::with_machine(false);
        computer.engine_with_machine = true;
        computer.failing = vec!["delete backend"];
        computer.cluster = vec![(true, "k3d-local-abc-server-0")];
        let failures = stop_with(&mut computer, &root, DELETE, &mut |_| {});
        println!("{:?}\n{failures:?}", computer.calls);
        let _ = std::fs::remove_dir_all(root.parent().unwrap());
        let at = |call: &str| {
            computer
                .calls
                .iter()
                .position(|done| done.starts_with(call))
        };
        assert!(at("start machine") < at("engine"), "{:?}", computer.calls);
        for call in ["compose down", "remove volumes", "remove images"] {
            assert!(at(call).is_some(), "{call}: {:?}", computer.calls);
        }
        assert!(at("remove machine").is_some(), "{failures:?}");
        assert_eq!(
            computer.calls.last().map(String::as_str),
            Some(format!("remove installation {}", root.display()).as_str())
        );
    }

    /**
    What isn't AuroBot's in its machine is looked at before anything in it stops: a container of
    the person's started with `--rm` would go, with its unnamed volumes, at `podman stop --all`.
    It keeps the machine, and nothing stops it.
    */
    #[test]
    fn nothing_but_aurobots_stops_before_the_look() {
        let mut theirs = Recorded::with_machine(true);
        theirs.removed_when_stopped = vec![(false, "scratch-run")];
        let (_, failures) = run(&mut theirs, DELETE);
        println!("theirs {:?} {failures:?}", theirs.calls);
        let asked = |call: &str| theirs.calls.iter().any(|done| done.starts_with(call));
        assert!(!asked("stop containers"), "{:?}", theirs.calls);
        assert!(!asked("remove machine"), "{:?}", theirs.calls);
        assert!(failures.iter().any(|line| line.contains("scratch-run")));
    }

    /**
    A machine named as AuroBot's with no record of making it (made by a release before that record,
    or its record removed with the installation folder) is AuroBot's own when both its connections,
    `aurobot` and `aurobot-root`, reach exactly that machine. Then it goes as one with a record does:
    started, AuroBot's own parts in it taken down, looked at, and removed with nothing else in it.
    Anything in it that isn't AuroBot's, or that can't be read, keeps it, and nothing in it stops
    before the look. Where only the name fits, it isn't started, stopped or removed.
    */
    #[test]
    fn a_machine_with_no_record_is_aurobots_by_its_name_and_both_connections() {
        let unrecorded = |running: bool, fits: Result<bool, String>| {
            let mut computer = Recorded::with_machine(running);
            computer.made = false;
            computer.fits = Some(fits);
            computer
        };
        let asked = |computer: &Recorded, call: &str| {
            computer.calls.iter().any(|done| done.starts_with(call))
        };
        for running in [false, true] {
            let mut clean = unrecorded(running, Ok(true));
            let (_, failures) = run(&mut clean, DELETE);
            println!("clean, running {running}: {:?} {failures:?}", clean.calls);
            assert!(failures.is_empty(), "{failures:?}");
            assert_eq!(
                asked(&clean, "start machine"),
                !running,
                "{:?}",
                clean.calls
            );
            for call in [
                "compose down",
                "stop containers",
                "stop machine",
                "remove machine",
            ] {
                assert!(asked(&clean, call), "{call}: {:?}", clean.calls);
            }
            assert_eq!(
                clean.calls.last().map(String::as_str),
                Some("remove installation /home/a/AuroBot")
            );
        }
        let mut container = unrecorded(false, Ok(true));
        container.theirs = vec![(true, "my-db")];
        let mut files = unrecorded(false, Ok(true));
        files.strays = vec![(true, "photos", Ok(false))];
        let mut unread = unrecorded(false, Ok(true));
        unread.strays = vec![(true, "photos", Err("timed out".to_owned()))];
        for kept in [&mut container, &mut files, &mut unread] {
            let (_, failures) = run(kept, DELETE);
            println!("kept: {:?} {failures:?}", kept.calls);
            assert!(!failures.is_empty());
            for call in ["stop containers", "remove machine"] {
                assert!(!asked(kept, call), "{call}: {:?}", kept.calls);
            }
            assert!(asked(
                kept,
                "remove installation /home/a/AuroBot keeping engine"
            ));
        }
        for fits in [
            Ok(false),
            Err("the connections couldn't be listed".to_owned()),
        ] {
            let mut named = unrecorded(false, fits);
            let (_, failures) = run(&mut named, DELETE);
            println!("only the name: {:?} {failures:?}", named.calls);
            assert!(!failures.is_empty());
            for call in [
                "start machine",
                "stop containers",
                "stop machine",
                "remove machine",
            ] {
                assert!(!asked(&named, call), "{call}: {:?}", named.calls);
            }
        }
    }

    /**
    Every release from 1.1.2 to 1.4.3 kept AuroBot's machine for something in it, then deleted the
    installation folder in the default place with the downloads, and with them the record of making
    the machine. With that gone, and nothing but AuroBot's left in it now, the next removal removes
    it: started, AuroBot's parts taken down, looked at, stopped and removed. (What becomes the
    default connection: `podman_default`'s
    `removing_aurobots_machine_while_it_is_the_default_never_picks_one_of_the_persons`.)
    */
    #[test]
    fn an_earlier_aurobot_whose_record_a_release_deleted_is_removed_once_clean() {
        let mut computer = Recorded::with_machine(false);
        computer.made = false;
        computer.fits = Some(Ok(true));
        let (_, failures) = run(&mut computer, DELETE);
        println!("{:?}\n{failures:?}", computer.calls);
        assert!(failures.is_empty(), "{failures:?}");
        let at = |call: &str| {
            computer
                .calls
                .iter()
                .position(|done| done.starts_with(call))
        };
        let order = [
            at("start machine"),
            at("compose down"),
            at("stop containers"),
            at("stop machine"),
            at("remove machine"),
            at("remove installation /home/a/AuroBot"),
        ];
        assert!(order.iter().all(Option::is_some), "{:?}", computer.calls);
        assert!(
            order.windows(2).all(|pair| pair[0] < pair[1]),
            "{:?}",
            computer.calls
        );
    }

    const KEEP: Asked = Asked { delete_data: false };
    const DELETE: Asked = Asked { delete_data: true };

    fn run(computer: &mut Recorded, asked: Asked) -> (Vec<String>, Vec<String>) {
        let mut said = Vec::new();
        let failures = stop_with(computer, Path::new("/home/a/AuroBot"), asked, &mut |line| {
            said.push(line.to_string())
        });
        (said, failures)
    }

    /// Uninstalling found AuroBot's machine, its containers and the backend still running with no
    /// app left to stop them. The uninstaller now stops them, and leaves the machine there, stopped,
    /// with the installation folder, for a reinstall to find.
    #[test]
    fn uninstalling_stops_what_aurobot_runs_and_leaves_its_machine_stopped() {
        let mut computer = Recorded::with_machine(true);
        let (said, failures) = run(&mut computer, KEEP);
        assert_eq!(
            computer.calls,
            [
                "machine aurobot",
                "engine /home/a/AuroBot",
                "compose down /home/a/AuroBot",
                "stop backend /home/a/AuroBot",
                "stop machine aurobot",
            ]
        );
        assert!(failures.is_empty(), "{failures:?}");
        assert_eq!(
            said,
            [
                "Stopping AuroBot.",
                "Stopping AuroBot's services.",
                "Stopping the software AuroBot runs on.",
            ]
        );
    }

    /// Box I: "Delete the application data" took the machine and left the installation folder whole,
    /// and the next install opened on a Start that could never work. Deleting the data now removes
    /// the backend AuroBot created while its engine still runs, then AuroBot's machine, then its
    /// files, last.
    #[test]
    fn deleting_the_data_removes_the_backend_the_machine_and_the_installation() {
        let mut computer = Recorded::with_machine(true);
        let (said, failures) = run(&mut computer, DELETE);
        assert_eq!(
            computer.calls,
            [
                "machine aurobot",
                "engine /home/a/AuroBot",
                "compose down /home/a/AuroBot",
                "stop backend /home/a/AuroBot",
                "delete backend /home/a/AuroBot",
                "remove volumes /home/a/AuroBot",
                "remove images /home/a/AuroBot",
                "stop containers aurobot",
                "stop machine aurobot",
                "remove machine aurobot",
                "remove installation /home/a/AuroBot",
            ]
        );
        assert!(failures.is_empty(), "{failures:?}");
        assert_eq!(
            said,
            [
                "Stopping AuroBot.",
                "Stopping AuroBot's services.",
                "Removing AuroBot's services.",
                "Removing AuroBot's data.",
                "Removing AuroBot's software.",
                "Stopping the software AuroBot runs on.",
                "Removing the software AuroBot runs on.",
                "Removing AuroBot's files.",
            ]
        );
    }

    /// The machine's disk is in `<install>\engine` on Windows. When `podman machine rm` fails, WSL
    /// still has the machine, so its folder stays: deleting the disk of a machine WSL still has
    /// leaves WSL with a machine that cannot start. AuroBot's other files still go. A machine that
    /// could not be found at all keeps the folder too.
    #[test]
    fn the_engine_folder_stays_when_the_machine_was_not_removed() {
        let mut computer = Recorded {
            failing: vec!["remove machine"],
            ..Recorded::with_machine(false)
        };
        let (_, failures) = run(&mut computer, DELETE);
        assert_eq!(
            computer.calls.last().map(String::as_str),
            Some("remove installation /home/a/AuroBot keeping engine")
        );
        assert_eq!(failures, ["Couldn't remove the software AuroBot runs on."]);

        let mut computer = Recorded {
            failing: vec!["machine aurobot"],
            ..Recorded::with_machine(false)
        };
        run(&mut computer, DELETE);
        assert_eq!(
            computer.calls.last().map(String::as_str),
            Some("remove installation /home/a/AuroBot keeping engine")
        );

        // No machine at all: nothing in WSL uses the folder, so it goes.
        let mut computer = Recorded::default();
        run(&mut computer, DELETE);
        assert_eq!(
            computer.calls.last().map(String::as_str),
            Some("remove installation /home/a/AuroBot")
        );
    }

    /// Box I: deleting the data removed `aurobot` with the backend's cluster still running (its stop
    /// had failed), the cluster's port rules stayed in WSL's shared network namespace, and the next
    /// install failed at "Opening AuroBot". Before the machine stops and goes, every container in it
    /// stops, and if they won't, AuroBot's port rules are removed. Not when the data stays: the
    /// machine stays too, and its next start clears its own dead rules.
    #[test]
    fn before_aurobots_machine_goes_its_containers_stop_or_its_port_rules_go() {
        let mut computer = Recorded::with_machine(true);
        run(&mut computer, DELETE);
        assert_eq!(
            computer.calls[7..],
            [
                "stop containers aurobot",
                "stop machine aurobot",
                "remove machine aurobot",
                "remove installation /home/a/AuroBot",
            ]
        );

        let mut computer = Recorded::with_machine(true);
        computer.failing = vec!["stop containers"];
        let (_, failures) = run(&mut computer, DELETE);
        assert_eq!(
            computer.calls[7..],
            [
                "stop containers aurobot",
                "clear port rules aurobot",
                "stop machine aurobot",
                "remove machine aurobot",
                "remove installation /home/a/AuroBot",
            ]
        );
        // Nothing the person can act on: said in the log only.
        assert!(failures.is_empty(), "{failures:?}");

        let mut computer = Recorded::with_machine(true);
        run(&mut computer, KEEP);
        assert!(
            computer
                .calls
                .iter()
                .all(|call| !call.starts_with("stop containers")
                    && !call.starts_with("clear port rules")),
            "{:?}",
            computer.calls
        );
    }

    /// A machine already stopped is left as it is, and when asked to go is started first, to be
    /// looked at, then stopped and removed.
    #[test]
    fn a_stopped_machine_is_left_or_removed_as_asked() {
        let mut computer = Recorded::with_machine(false);
        run(&mut computer, KEEP);
        assert!(
            computer
                .calls
                .iter()
                .all(|call| !call.ends_with("machine aurobot") || call == "machine aurobot"),
            "{:?}",
            computer.calls
        );

        let mut computer = Recorded::with_machine(false);
        run(&mut computer, DELETE);
        assert_eq!(
            computer.calls[..2],
            ["machine aurobot", "start machine aurobot"]
        );
        assert_eq!(
            computer.calls[8..],
            [
                "stop containers aurobot",
                "stop machine aurobot",
                "remove machine aurobot",
                "remove installation /home/a/AuroBot"
            ]
        );
    }

    /// Docker, or no Podman machine of AuroBot's: the containers stop and no machine is touched.
    /// The installation's files still go when the data is deleted.
    #[test]
    fn without_aurobots_machine_no_machine_is_touched() {
        let mut computer = Recorded {
            engine: Some(Address::new(Engine::Docker, None)),
            ..Recorded::default()
        };
        run(&mut computer, DELETE);
        assert!(computer
            .calls
            .iter()
            .all(|call| !call.starts_with("stop machine") && !call.starts_with("remove machine")));
        assert!(computer
            .calls
            .contains(&"compose down /home/a/AuroBot".to_string()));
        // Docker keeps AuroBot's data and software after its containers go, unless they are
        // removed too: a new installation found the old one's database and Bots' files there.
        assert!(computer
            .calls
            .contains(&"remove volumes /home/a/AuroBot".to_string()));
        assert!(computer
            .calls
            .contains(&"remove images /home/a/AuroBot".to_string()));
        assert_eq!(
            computer.calls.last().unwrap(),
            "remove installation /home/a/AuroBot"
        );
    }

    /// The only machine named is AuroBot's own, whatever the engine AuroBot ran on: one of the
    /// person's machines is never stopped or removed.
    #[test]
    fn only_aurobots_own_machine_is_ever_named() {
        let mut computer = Recorded::with_machine(true);
        computer.engine = Some(Address::new(
            Engine::Podman,
            Some("podman-machine-default-root".into()),
        ));
        run(&mut computer, DELETE);
        let machines: Vec<&String> = computer
            .calls
            .iter()
            .filter(|call| call.contains("machine"))
            .collect();
        assert!(!machines.is_empty());
        assert!(
            machines.iter().all(|call| call.ends_with(" aurobot")),
            "{machines:?}"
        );
    }

    /// No engine answering (AuroBot's machine already stopped, say): nothing to take down, and the
    /// machine and the files are still dealt with.
    #[test]
    fn with_no_engine_answering_only_the_machine_and_the_files_are_dealt_with() {
        let mut computer = Recorded::with_machine(false);
        computer.engine = None;
        let (_, failures) = run(&mut computer, DELETE);
        assert_eq!(
            computer.calls,
            [
                "machine aurobot",
                "start machine aurobot",
                "engine /home/a/AuroBot",
                "stop containers aurobot",
                "stop machine aurobot",
                "remove machine aurobot",
                "remove installation /home/a/AuroBot"
            ]
        );
        assert!(failures.is_empty());
    }

    /// One step failing never keeps the rest from running, and each failure is reported.
    #[test]
    fn a_failed_step_does_not_stop_the_rest() {
        let mut computer = Recorded::with_machine(true);
        computer.failing = vec!["compose down", "stop machine"];
        let (_, failures) = run(&mut computer, DELETE);
        assert_eq!(computer.calls.len(), 11, "{:?}", computer.calls);
        // Plain words for the person (box I's details said "computer namespace" and an exit
        // code); the engine's own words go to the log.
        assert_eq!(
            failures,
            [
                "Couldn't stop AuroBot.",
                "Couldn't stop the software AuroBot runs on.",
            ]
        );
    }

    /// Nothing the uninstaller shows names the parts inside AuroBot: none of the copy guard's
    /// words (`tests/plain-setup-words.test.ts`), and never an engine's own message.
    #[test]
    fn the_uninstallers_lines_are_plain_words() {
        let mut computer = Recorded::with_machine(true);
        computer.failing = vec![
            "compose down",
            "stop backend",
            "delete backend",
            "remove volumes",
            "remove images",
            "stop machine",
            "remove machine",
            "remove installation",
        ];
        let (said, failures) = run(&mut computer, DELETE);
        assert_eq!(failures.len(), 8, "{failures:?}");
        let technical = [
            "podman",
            "engine",
            "container",
            "compose",
            "back end",
            "backend",
            "cluster",
            "namespace",
            "machine",
            "exit",
            "failed",
            "intelligence",
        ];
        for line in said.iter().chain(&failures) {
            let lower = line.to_lowercase();
            for word in technical {
                assert!(!lower.contains(word), "{word} in: {line}");
            }
        }
    }

    /// What box I found left in `~\AuroBot` after "Delete the application data", by name.
    const LEFT_ON_BOX_I: [&str; 18] = [
        ".copilotkit/local.json",
        ".langchain/chatgpt-auth.json",
        ".aurobot/marker",
        ".secrets/KEY_ENCRYPTION_KEY.dpapi",
        "aurobot-engine/bin/docker-compose.exe",
        ".env",
        ".env.aurobot-installation-id",
        ".gitignore",
        ".aurobot-deployment",
        ".aurobot-desktop-telemetry.yml",
        ".aurobot-engine.json",
        ".aurobot-launched.json",
        ".aurobot-local-eval.json",
        ".aurobot-prepared.json",
        ".aurobot-project.json",
        ".aurobot-saved.json",
        "container-images.json",
        "docker-compose.yml",
    ];

    fn installation(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let home = crate::test_support::temp_root(name);
        let root = home.join("AuroBot");
        for entry in LEFT_ON_BOX_I {
            let path = root.join(entry);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "x").unwrap();
        }
        std::fs::write(root.join(".gitignore"), CLI_GITIGNORE).unwrap();
        (home, root)
    }

    /// What the backend's tool appends in AuroBot's folder (as `local_eval`'s tests have it): rules
    /// for `.env` files alone.
    const CLI_GITIGNORE: &str = ".env\n.env.*\n!.env.example\n";

    /**
    Seen on a test Mac (runtime 5, Dec 28): after the move removed Regular, `~/AuroBot` was left with
    two files, `.gitignore` (23 bytes) and the install token's mark (96 bytes, the sentence it
    always holds). The mark wasn't taken for AuroBot's, so it stayed, and the folder with it. Now
    both go, and the folder; a mark or a `.gitignore` the person changed stays, and the folder too.
    */
    #[test]
    fn the_install_tokens_mark_and_the_tools_gitignore_go_unless_changed() {
        let (home, root) = installation("uninstall-mark");
        std::fs::write(
            root.join(crate::install_token::MARK),
            crate::install_token::MARK_TEXT,
        )
        .unwrap();
        remove_installation(&root, Some(&home), false).unwrap();
        assert!(
            !root.exists(),
            "left: {:?}",
            std::fs::read_dir(&root)
                .map(|entries| entries
                    .map(|entry| entry.unwrap().file_name())
                    .collect::<Vec<_>>())
                .ok()
        );

        let (home_changed, root_changed) = installation("uninstall-mark-changed");
        std::fs::write(root_changed.join(crate::install_token::MARK), "mine\n").unwrap();
        std::fs::write(root_changed.join(".gitignore"), "*.psd\n").unwrap();
        remove_installation(&root_changed, Some(&home_changed), false).unwrap();
        assert!(root_changed.join(crate::install_token::MARK).exists());
        assert!(root_changed.join(".gitignore").exists());
        assert!(!root_changed.join(".env").exists());
        let _ = std::fs::remove_dir_all(home);
        let _ = std::fs::remove_dir_all(home_changed);
    }

    /// The `.gitignore` the backend's tool writes for its stack's record is AuroBot's; one with a
    /// rule of the person's beside it, or any other rule, is theirs.
    #[test]
    fn the_tools_stack_rule_is_aurobots_and_a_rule_beside_it_is_the_persons() {
        let gitignore = |text| written_unchanged(".gitignore", Some(text));
        assert!(gitignore(".copilotkit/local.json\n"));
        assert!(gitignore(".env\n.env.*\n.copilotkit/local.json\n"));
        assert!(!gitignore(".copilotkit/local.json\n*.psd\n"));
        assert!(!gitignore(".copilotkit/\n"));
        assert!(!gitignore(""));
    }

    /// The engine folder in `root`, as `podman machine rm` can leave it: the machine's folder,
    /// empty, with the disk already gone. Returns the engine folder.
    fn engine_left_by_podman(root: &Path) -> std::path::PathBuf {
        let engine = root.join("engine");
        std::fs::create_dir_all(engine.join("containers/podman/machine/wsl/wsldist/aurobot"))
            .unwrap();
        engine
    }

    /// The machine's disk is in `<install>\engine`. Once the machine is removed, the folder Podman
    /// leaves there goes with AuroBot's other files, and a file of the person's still stays.
    #[test]
    fn deleting_the_data_removes_the_engine_folder() {
        let (home, root) = installation("uninstall-engine-folder");
        let engine = engine_left_by_podman(&root);
        std::fs::write(root.join("notes.txt"), "mine").unwrap();
        remove_installation(&root, Some(&home), false).unwrap();
        assert!(!engine.exists(), "{:?}", std::fs::read_dir(&engine).ok());
        assert!(root.join("notes.txt").exists());

        // Kept when WSL may still have the machine: AuroBot's other files go, the engine folder stays.
        let (home_kept, root_kept) = installation("uninstall-engine-folder-kept");
        let kept = engine_left_by_podman(&root_kept);
        remove_installation(&root_kept, Some(&home_kept), true).unwrap();
        assert!(kept.exists());
        assert!(!root_kept.join(".env").exists());
        let _ = std::fs::remove_dir_all(home_kept);

        // With nothing of the person's in it, the installation folder goes too.
        let (home_alone, root_alone) = installation("uninstall-engine-folder-alone");
        engine_left_by_podman(&root_alone);
        remove_installation(&root_alone, Some(&home_alone), false).unwrap();
        assert!(!root_alone.exists());
        let _ = std::fs::remove_dir_all(home);
        let _ = std::fs::remove_dir_all(home_alone);
    }

    /// What a Windows box had in `%USERPROFILE%\AuroBot\aurobot-engine` after "Delete the
    /// application data", about 128 MB: the downloads are always there, whichever folder AuroBot
    /// was installed in. Returns the downloads folder.
    fn downloads_in(home: &Path) -> std::path::PathBuf {
        let downloads = home.join("AuroBot").join("aurobot-engine");
        for entry in [
            "bin/docker-compose.exe",
            "podman-installer.exe",
            "machine.tar.zst",
            "podman-default-before.json",
        ] {
            let path = downloads.join(entry);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "x").unwrap();
        }
        downloads
    }

    /// A Windows box: "Delete the application data" removed the installation and left
    /// `%USERPROFILE%\AuroBot\aurobot-engine`, because only the installation folder was looked in.
    /// Now the downloads go too, and the default folder once it is empty. Nothing else in the
    /// home folder is touched.
    #[test]
    fn deleting_the_data_removes_the_downloads_wherever_aurobot_was_installed() {
        let home = crate::test_support::temp_root("uninstall-downloads");
        let root = home.join("Elsewhere").join("AuroBot");
        for entry in LEFT_ON_BOX_I {
            let path = root.join(entry);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "x").unwrap();
        }
        std::fs::write(root.join(".gitignore"), CLI_GITIGNORE).unwrap();
        let downloads = downloads_in(&home);
        std::fs::write(home.join("notes.txt"), "mine").unwrap();
        std::fs::create_dir_all(home.join("Documents")).unwrap();
        std::fs::create_dir_all(home.join("aurobot-engine")).unwrap();

        remove_installation(&root, Some(&home), false).unwrap();
        assert!(!root.exists());
        assert!(!downloads.exists(), "the downloads were left");
        assert!(
            !home.join("AuroBot").exists(),
            "the empty default folder was left"
        );
        assert!(home.join("notes.txt").exists());
        assert!(home.join("Documents").exists());
        assert!(home.join("aurobot-engine").exists());
        let _ = std::fs::remove_dir_all(&home);
    }

    /// The downloads stay with the machine: without "Delete the application data", and when the
    /// machine was not removed. A file of the person's in the default folder keeps the folder.
    #[test]
    fn the_downloads_stay_with_the_machine_and_a_persons_file_keeps_its_folder() {
        let home = crate::test_support::temp_root("uninstall-downloads-kept");
        let root = home.join("Elsewhere");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(".aurobot-deployment"), "x").unwrap();
        let downloads = downloads_in(&home);
        remove_installation(&root, Some(&home), true).unwrap();
        assert!(downloads.join("podman-default-before.json").exists());

        std::fs::write(home.join("AuroBot").join("notes.txt"), "mine").unwrap();
        remove_installation(&root, Some(&home), false).unwrap();
        assert!(!downloads.exists());
        assert!(home.join("AuroBot").join("notes.txt").exists());
        let _ = std::fs::remove_dir_all(&home);
    }

    /**
    FOUND ON THE TEST MAC (Dec 29, 2026): Remove kept AuroBot's machine, and said its engine folder
    and the downloads stay, yet `~/AuroBot` was gone, the record of the person's default Podman
    connection with it: installed in the default folder, as on every Mac, the downloads are in the
    installation folder, and they went as one of AuroBot's own files there. They stay with the
    machine, as they do when it was installed elsewhere, and the folder with them.
    */
    #[test]
    fn the_downloads_stay_with_the_machine_when_installed_in_the_default_folder() {
        let home = crate::test_support::temp_root("uninstall-downloads-default-folder");
        let root = home.join("AuroBot");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(".aurobot-deployment"), "x").unwrap();
        std::fs::write(root.join(".env"), "x").unwrap();
        let downloads = downloads_in(&home);
        remove_installation(&root, Some(&home), true).unwrap();
        let record = downloads.join("podman-default-before.json").exists();
        let env = root.join(".env").exists();
        let _ = std::fs::remove_dir_all(&home);
        assert!(record, "the record went with the machine kept");
        assert!(!env, "the installation's own files stayed");
    }

    /// A link where the downloads would be is removed as a link: what it points to stays.
    #[cfg(unix)]
    #[test]
    fn a_link_in_place_of_the_downloads_is_never_followed() {
        let home = crate::test_support::temp_root("uninstall-downloads-link");
        let elsewhere = home.join("Keep");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("mine.txt"), "mine").unwrap();
        std::fs::create_dir_all(home.join("AuroBot")).unwrap();
        std::os::unix::fs::symlink(&elsewhere, home.join("AuroBot").join("aurobot-engine"))
            .unwrap();
        remove_installation(&home.join("Elsewhere"), Some(&home), false).unwrap();
        assert!(elsewhere.join("mine.txt").exists());
        assert!(!home.join("AuroBot").exists());
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn deleting_the_data_removes_the_whole_installation_folder_aurobot_made() {
        let (home, root) = installation("uninstall-whole-folder");
        remove_installation(&root, Some(&home), false).unwrap();
        assert!(!root.exists(), "{:?}", std::fs::read_dir(&root).ok());
        assert!(home.exists());
        let _ = std::fs::remove_dir_all(home);
    }

    /// A folder the person chose that holds files of theirs keeps them, and stays.
    #[test]
    fn a_file_of_the_persons_stays_with_its_folder() {
        let (home, root) = installation("uninstall-persons-file");
        std::fs::write(root.join("notes.txt"), "mine").unwrap();
        std::fs::create_dir_all(root.join("photos")).unwrap();
        remove_installation(&root, Some(&home), false).unwrap();
        let mut left: Vec<String> = std::fs::read_dir(&root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, [".gitignore", "notes.txt", "photos"]);
        let _ = std::fs::remove_dir_all(home);
    }

    /// Never the home folder, a folder above it, a drive's root, or a folder AuroBot didn't record.
    #[test]
    fn only_a_folder_aurobot_recorded_is_ever_touched() {
        let (home, root) = installation("uninstall-refusals");
        // The home folder itself, holding AuroBot's records, and the folder above it.
        for entry in LEFT_ON_BOX_I {
            let path = home.join(entry);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "x").unwrap();
        }
        assert!(remove_installation(&home, Some(&home), false).is_err());
        assert!(remove_installation(home.parent().unwrap(), Some(&home), false).is_err());
        assert!(home.join(".env").exists());
        let drive = Path::new(if cfg!(windows) { "C:\\" } else { "/" });
        assert!(remove_installation(drive, Some(&home), false).is_err());
        assert!(remove_installation(Path::new("AuroBot"), Some(&home), false).is_err());

        // A folder with none of AuroBot's records: nothing in it goes.
        let engine = engine_left_by_podman(&root);
        for record in RECORDS {
            // What the removal of an earlier AuroBot left is on record only once there was any.
            if record != crate::regular_leftovers::FILE {
                std::fs::remove_file(root.join(record)).unwrap();
            }
        }
        remove_installation(&root, Some(&home), false).unwrap();
        assert!(root.join(".env").exists());
        assert!(root.join(".secrets").exists());
        assert!(engine.exists());
        let _ = std::fs::remove_dir_all(home);
    }

    /// A native Self-Contained installation as Start leaves it: its record, the database, the logs,
    /// the keys and the stored files, in a folder of AuroBot's own. Returns (home, root).
    fn native_installation(label: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let home = crate::test_support::temp_root(label);
        let root = home.join("Application Support").join("embedded-postgres");
        for entry in [
            NATIVE_RECORD,
            "postgres/PG_VERSION",
            "postgres/base/1/1259",
            "logs/aurobot.log",
            "logs/postgres.log.1",
            "intelligence-objects/bucket/object",
            "aurobot-objects/files/one",
            "intelligence-receipt-keys.json",
            ".aurobot-intelligence-organization",
            ".aurobot-local-evaluation-identity.json",
        ] {
            let path = root.join(entry);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "x").unwrap();
        }
        (home, root)
    }

    /// Native, kept after its move to AuroBot Cloud: when only the kept id can't be removed, the
    /// native record stays with it, so the next removal still finds a native installation and
    /// finishes. The record goes only once the id is gone.
    #[cfg(unix)]
    #[test]
    fn a_native_record_stays_until_the_kept_id_is_gone() {
        use std::os::unix::fs::PermissionsExt;
        let (home, root) = native_installation("uninstall-native-kept-id");
        // An id that can't be removed: here a folder whose files can't be.
        let id = root.join(crate::move_waiting::KEPT_ID_FILE);
        std::fs::create_dir_all(&id).unwrap();
        std::fs::write(id.join("held"), "x").unwrap();
        std::fs::set_permissions(&id, std::fs::Permissions::from_mode(0o500)).unwrap();
        let first = remove_native_installation(&root, Some(&home));
        let record_after_first = root.join(NATIVE_RECORD).exists();
        std::fs::set_permissions(&id, std::fs::Permissions::from_mode(0o700)).unwrap();
        let second = remove_native_installation(&root, Some(&home));
        let gone = !root.exists();
        let _ = std::fs::remove_dir_all(&home);
        println!(
            "first {first:?}, record kept {record_after_first}; second {second:?}, gone {gone}"
        );
        assert!(first.is_err());
        assert!(record_after_first, "the native record went before the id");
        assert_eq!(second, Ok(()));
        assert!(gone);
    }

    /// Move to Cloud on native: the native installation is AuroBot's, so it is counted and removed
    /// whole: the database, the logs, the keys. Nothing beside it is touched.
    #[test]
    fn a_native_installation_is_counted_and_removed_whole() {
        let (home, root) = native_installation("uninstall-native");
        let beside = root.parent().unwrap().join("notes.txt");
        std::fs::write(&beside, "mine").unwrap();

        let parts = installation_parts(&root, Some(&home));
        for owned in [
            "postgres",
            "logs",
            "intelligence-objects",
            "aurobot-objects",
            "intelligence-receipt-keys.json",
            NATIVE_RECORD,
        ] {
            assert!(
                parts.contains(&root.join(owned)),
                "{owned} not counted: {parts:?}"
            );
        }

        remove_installation(&root, Some(&home), false).unwrap();
        assert!(!root.exists(), "{:?}", std::fs::read_dir(&root).ok());
        assert!(beside.exists());
        let _ = std::fs::remove_dir_all(home);
    }

    /// A Computer run folder a crash left (`ob-vm-<32 hex>` in `/private/tmp`, which can hold the
    /// initialization media with the Computer's token) goes with a native installation. A folder
    /// of another name, or a link with that name, stays, and so does what a link points at.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_native_installation_takes_the_computer_run_folders_a_crash_left() {
        use std::os::unix::fs::PermissionsExt as _;
        let (home, root) = native_installation("uninstall-native-run-folders");
        let parent = crate::native_dirs::run_folder_parent().unwrap();
        let private = |path: &Path| {
            std::fs::create_dir(path).unwrap();
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
        };
        let name = |suffix: &str| format!("ob-vm-{}{suffix}", uuid::Uuid::new_v4().simple());
        let left = parent.join(name(""));
        private(&left);
        std::fs::write(left.join("seed.iso"), "COMPUTER_TOKEN=x").unwrap();
        let near_miss = parent.join(name("0"));
        private(&near_miss);
        let target = home.join("person");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("keep.txt"), "mine").unwrap();
        let link = parent.join(name(""));
        std::os::unix::fs::symlink(&target, &link).unwrap();

        remove_installation(&root, Some(&home), false).unwrap();
        let left_stayed = left.exists();
        let near_miss_stayed = near_miss.exists();
        let link_stayed = std::fs::symlink_metadata(&link).is_ok();
        let _ = std::fs::remove_dir_all(&left);
        let _ = std::fs::remove_dir_all(&near_miss);
        let _ = std::fs::remove_file(&link);
        println!(
            "left_stayed={left_stayed} near_miss_stayed={near_miss_stayed} link_stayed={link_stayed}"
        );
        assert!(!left_stayed, "the leftover run folder stayed");
        assert!(near_miss_stayed);
        assert!(link_stayed);
        assert!(target.join("keep.txt").exists());
        let _ = std::fs::remove_dir_all(home);
    }

    fn args(list: &[&str]) -> Vec<OsString> {
        std::iter::once("aurobot-desktop.exe")
            .chain(list.iter().copied())
            .map(OsString::from)
            .collect()
    }

    #[test]
    fn the_uninstallers_arguments_are_read_and_nothing_else_is() {
        assert_eq!(asked(&args(&[COMMAND])), Some(KEEP));
        assert_eq!(asked(&args(&[COMMAND, DELETE_DATA])), Some(DELETE));
        assert_eq!(asked(&args(&[])), None);
        assert_eq!(asked(&args(&["aurobot://open"])), None);
        assert_eq!(asked(&args(&[DELETE_DATA])), None);
    }

    /// The text of `hooks.nsh`'s macro `name`, between `!macro name` and `!macroend`.
    fn nsis_macro(name: &str) -> String {
        include_str!("../windows/hooks.nsh")
            .split(&format!("!macro {name}\n"))
            .nth(1)
            .and_then(|rest| rest.split("!macroend").next())
            .unwrap_or_else(|| panic!("hooks.nsh has no {name}"))
            .to_string()
    }

    /// The arguments of each `--stop-for-uninstall` run in `text`, as the app receives them.
    fn runs_in(text: &str) -> Vec<Vec<OsString>> {
        text.lines()
            .filter(|line| line.contains(COMMAND))
            .map(|line| {
                let command = line
                    .split("'\"$INSTDIR\\${MAINBINARYNAME}.exe\" ")
                    .nth(1)
                    .and_then(|rest| rest.split('\'').next())
                    .unwrap_or_else(|| panic!("no command in {line}"));
                std::iter::once("aurobot-desktop.exe")
                    .chain(command.split(' '))
                    .map(OsString::from)
                    .collect()
            })
            .collect()
    }

    /// The uninstaller runs the stop on a real uninstall only, closes a running AuroBot first, and
    /// asks for the data to go only when "Delete the application data" is ticked. What it runs is
    /// what the app reads.
    #[test]
    fn the_uninstaller_stops_aurobot_on_uninstall_and_deletes_only_with_the_data() {
        let hook = nsis_macro("NSIS_HOOK_PREUNINSTALL");
        let real = hook
            .split("${If} $UpdateMode <> 1")
            .nth(1)
            .and_then(|rest| rest.split("${EndIf}").next())
            .expect("the stop runs only when $UpdateMode isn't 1");
        assert!(
            real.contains("!insertmacro AUROBOT_STOP_WHAT_AUROBOT_RUNS"),
            "{hook}"
        );
        assert_eq!(hook.matches("AUROBOT_STOP_WHAT_AUROBOT_RUNS").count(), 1);

        let stop = nsis_macro("AUROBOT_STOP_WHAT_AUROBOT_RUNS");
        let close = stop
            .find("!insertmacro CheckIfAppIsRunning")
            .expect("a running AuroBot is closed first");
        assert!(close < stop.find(COMMAND).unwrap());
        let ticked = stop
            .split("${If} $DeleteAppDataCheckboxState = 1")
            .nth(1)
            .and_then(|rest| rest.split("${Else}").next())
            .expect("the box decides whether the data goes");
        let unticked = stop
            .split("${Else}")
            .nth(1)
            .and_then(|rest| rest.split("${EndIf}").next())
            .unwrap();
        assert_eq!(
            runs_in(ticked)
                .iter()
                .map(|run| asked(run))
                .collect::<Vec<_>>(),
            [Some(DELETE)]
        );
        assert_eq!(
            runs_in(unticked)
                .iter()
                .map(|run| asked(run))
                .collect::<Vec<_>>(),
            [Some(KEEP)]
        );
        assert_eq!(runs_in(&stop).len(), 2);
    }

    /// The uninstaller can't be run again from where it says a step failed: it never says to
    /// choose Remove again, and keeps the rest.
    #[test]
    fn the_uninstaller_never_says_to_choose_remove_again() {
        let kept = machine_kept(MACHINE_NAMED, IMAGES_UNCHECKED);
        let said = said_by_uninstaller(kept.clone());
        println!("{said}");
        assert!(kept.contains("Choose Remove"), "{kept}");
        assert_eq!(
            said,
            format!(
                "{} the software AuroBot runs on, because AuroBot couldn't check the software in \
                 it. If it keeps failing, remove the machine with Podman yourself.",
                crate::regular_leftovers::KEPT
            )
        );
    }
}
