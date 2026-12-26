//! Mandy Voice on PengVIn (Linux): the Windows loader's job (`source/loader/`), done the PengVIn way.
//!
//! - The rebuilt archives (`vicerpf mod pack`, written by `install-pengvin.sh` into this mod's data
//!   folder, `<mods>/.pengvin/data/mandy-voice/rpf/`) are shown to the game in place of its own
//!   with PengVIn's file overlay. Nothing in the game folder is written, linked or renamed.
//! - The game refuses archives it did not sign, so the signature switch is turned off in memory,
//!   and the two "corrupted .rpf" int3 assertions that vicerpf's smaller archives trip are NOPed.
//!   Same bytes, same checks as the Windows loader; written before the game starts
//!   (`stage_patch`), or while it runs (`patch_live`) if its code is not there yet.
//!
//! The log is `mandy-voice.log` in the data folder, beside `rpf/`.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use pengvin_mod::{declare_mod, Host, LogLevel, NativeMod};

const VERSION: &str = "2.1.0 (PengVIn build)";

/// The game this is for: game_scarlett_master.exe of the Xbox version 1.0.2.1, by its PE header.
const GAME_TIMESTAMP: u32 = 0x6AF7_83D4;
const GAME_SIZE_OF_IMAGE: u32 = 0x0B06_D000;

/// One byte patch: `expected` must be at `rva`, `new` goes there.
struct Patch {
    what: &'static str,
    rva: usize,
    expected: &'static [u8],
    new: &'static [u8],
}

/// The archive signature switch: `mov al,[rdx+8]; test al,1; sete dl; jmp ...`; `sete dl`
/// (at +5) becomes `xor dl,dl; nop`, so every archive counts as signed.
/// The two "Corrupted or truncated .rpf archive" assertions (`...; jnz +1; int3`): the int3
/// becomes a nop. The expected bytes include what precedes each site, as the Windows loader checks.
const PATCHES: &[Patch] = &[
    Patch {
        what: "archive signature switch",
        rva: 0x008E_C200,
        expected: &[0x8A, 0x42, 0x08, 0xA8, 0x01, 0x0F, 0x94, 0xC2, 0xE9],
        new: &[0x8A, 0x42, 0x08, 0xA8, 0x01, 0x30, 0xD2, 0x90, 0xE9],
    },
    Patch {
        what: "rpf block lookup assertion",
        rva: 0x029D_EFB1 - 11,
        expected: &[0x8B, 0x07, 0xF7, 0xD0, 0xA9, 0xFF, 0xFF, 0x3F, 0x00, 0x75, 0x01, 0xCC],
        new: &[0x8B, 0x07, 0xF7, 0xD0, 0xA9, 0xFF, 0xFF, 0x3F, 0x00, 0x75, 0x01, 0x90],
    },
    Patch {
        what: "rpf boot check assertion",
        rva: 0x01CE_6E13 - 4,
        expected: &[0x84, 0xC0, 0x75, 0x01, 0xCC],
        new: &[0x84, 0xC0, 0x75, 0x01, 0x90],
    },
];

static LOG_FILE: OnceLock<PathBuf> = OnceLock::new();
static LOG_LOCK: Mutex<()> = Mutex::new(());

fn log(host: Option<Host>, level: LogLevel, line: &str) {
    if let Some(host) = host {
        host.log(level, line);
    }
    let Some(file) = LOG_FILE.get() else { return };
    let _held = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file) {
        let _ = writeln!(f, "{}  {line}", utc_now());
    }
}

/// The time now, UTC, as `YYYY-MM-DD HH:MM:SSZ`.
fn utc_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
    // Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}Z",
        rem / 3_600,
        rem % 3_600 / 60,
        rem % 60
    )
}

/// Every file below `dir`, as (path relative to `dir` with `/`, absolute path).
fn files_below(dir: &Path, rel: &str, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        // `.built-from` and other notes of the installer's are not the game's.
        if name.starts_with('.') {
            continue;
        }
        let next = if rel.is_empty() { name } else { format!("{rel}/{name}") };
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() {
            files_below(&entry.path(), &next, out);
        } else if kind.is_file() {
            out.push((next, entry.path()));
        }
    }
}

pub struct MandyVoice {
    host: Host,
    /// Patches still to write while the game runs (their code was not there before boot).
    pending: AtomicBool,
    tries: AtomicU32,
}

impl MandyVoice {
    fn at(&self, p: &Patch) -> usize {
        self.host.title_base() + p.rva
    }

    fn bytes_at(&self, p: &Patch) -> Option<Vec<u8>> {
        let mut b = vec![0u8; p.expected.len()];
        self.host.memory().read(self.at(p), &mut b).then_some(b)
    }

    /// How the code stands: all original, all ours, or neither (not loaded yet, another build).
    fn state(&self) -> Option<bool> {
        let mut original = true;
        let mut ours = true;
        for p in PATCHES {
            let b = self.bytes_at(p)?;
            original &= b == p.expected;
            ours &= b == p.new;
        }
        if ours {
            Some(true)
        } else if original {
            Some(false)
        } else {
            None
        }
    }

    fn write(&self, preboot: bool) -> Result<(), String> {
        for p in PATCHES {
            let at = self.at(p);
            // SAFETY: the bytes at `at` were checked against `expected` (the host checks again);
            // the new ones are the same instructions with one changed, as on Windows.
            let ok = unsafe {
                if preboot {
                    self.host.hooks().stage_patch(at, p.expected, p.new)
                } else {
                    self.host.memory_ext().patch_live(at, Some(p.expected), p.new)
                }
            };
            if !ok {
                let how = if preboot { "stage_patch" } else { "patch_live" };
                return Err(format!("{}: PengVIn's {how} refused {at:#x} (see PengVIn's log)", p.what));
            }
            log(
                Some(self.host),
                LogLevel::Info,
                &format!("{} off at game+{:#x} ({})", p.what, p.rva, if preboot { "staged" } else { "live" }),
            );
        }
        Ok(())
    }

    /// Shows every rebuilt archive under `rpf/` at its place in the game's folder.
    fn overlay(&self) -> usize {
        let rpf = Path::new(self.host.data_dir()).join("rpf");
        let mut files = Vec::new();
        files_below(&rpf, "", &mut files);
        files.sort();
        let mut shown = 0usize;
        for (rel, abs) in &files {
            let size = std::fs::metadata(abs).map(|m| m.len()).unwrap_or(0);
            match self.host.files().overlay(rel, &abs.to_string_lossy()) {
                Some(_) => {
                    shown += 1;
                    log(Some(self.host), LogLevel::Info, &format!("overlay: {rel} ({size} bytes)"));
                }
                None => log(
                    Some(self.host),
                    LogLevel::Error,
                    &format!("overlay REFUSED for {rel} (PengVIn's log says why; symlinks are not accepted)"),
                ),
            }
        }
        if files.is_empty() {
            log(
                Some(self.host),
                LogLevel::Warn,
                &format!("no rebuilt archives in {}: run install-pengvin.sh; the game keeps Lucia's voice", rpf.display()),
            );
        }
        shown
    }
}

impl NativeMod for MandyVoice {
    fn init(host: Host) -> Result<Self, String> {
        let data = PathBuf::from(host.data_dir());
        let _ = std::fs::create_dir_all(&data);
        let file = data.join("mandy-voice.log");
        if std::fs::metadata(&file).is_ok_and(|m| m.len() > 4 * 1024 * 1024) {
            let _ = std::fs::remove_file(&file);
        }
        let _ = LOG_FILE.set(file);
        log(Some(host), LogLevel::Info, &format!("mandy-voice {VERSION} loaded"));
        let (stamp, size) = (host.title_timestamp(), host.title_image_size());
        if stamp != GAME_TIMESTAMP || size != GAME_SIZE_OF_IMAGE {
            let why = format!(
                "this is not game_scarlett_master.exe 1.0.2.1 (PE stamp {stamp:#010x}, image {size:#x}): the mod stays off"
            );
            log(Some(host), LogLevel::Error, &why);
            return Err(why);
        }
        Ok(Self { host, pending: AtomicBool::new(false), tries: AtomicU32::new(0) })
    }

    fn register(&self, host: Host) -> Result<(), String> {
        log(Some(host), LogLevel::Info, &format!("game at {:#x} (1.0.2.1)", host.title_base()));
        match self.state() {
            Some(false) => self.write(true)?,
            Some(true) => log(Some(host), LogLevel::Info, "checks already off"),
            None => {
                log(Some(host), LogLevel::Info, "game code not in place yet: the checks go off once it is");
                self.pending.store(true, Relaxed);
            }
        }
        let shown = self.overlay();
        log(Some(host), LogLevel::Info, &format!("{shown} rebuilt archive(s) shown in place of the game's"));
        Ok(())
    }

    fn tick(&self, _frame: u32, _dt: f64, _player_ready: bool) {
        if !self.pending.load(Relaxed) {
            return;
        }
        let n = self.tries.fetch_add(1, Relaxed);
        match self.state() {
            Some(true) => {
                self.pending.store(false, Relaxed);
            }
            Some(false) => {
                self.pending.store(false, Relaxed);
                if let Err(e) = self.write(false) {
                    log(Some(self.host), LogLevel::Error, &e);
                }
            }
            None if n > 60 * 300 => {
                self.pending.store(false, Relaxed);
                log(
                    Some(self.host),
                    LogLevel::Error,
                    "the checks' code never matched (another game build?): rebuilt archives will be refused",
                );
            }
            None => {}
        }
    }

    fn shutdown(&self) {
        log(None, LogLevel::Info, "mandy-voice stopped");
    }
}

declare_mod!(MandyVoice);
