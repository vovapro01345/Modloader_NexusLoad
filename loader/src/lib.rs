//! NexusLoad bootstrap for Minecraft Rust Edition 0.13.
//! The mre-run profile calls loader_main(game_library_path, path_len).
use mc_api::{Extension, Host, ABI};
use std::{
    ffi::c_void,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

type AbiFn = unsafe extern "C" fn() -> u32;
type InitFn = unsafe extern "C" fn(*const Host);
type TickFn = unsafe extern "C" fn(*const Host, f32);
type EventFn = unsafe extern "C" fn(*const Host, u32, i32, i32, i32, u8);
type ExtendFn = unsafe extern "C" fn(*const Extension) -> bool;
type MainFn = extern "C" fn() -> i32;

const DISABLED_FILE: &str = "mods/disabled.txt";

struct LoadedMod {
    name: String,
    init: Option<InitFn>,
    tick: Option<TickFn>,
    event: Option<EventFn>,
    // Function pointers must never outlive the library they came from.
    _library: libloading::Library,
}

static MODS: Mutex<Vec<LoadedMod>> = Mutex::new(Vec::new());

fn mod_files() -> Vec<(String, PathBuf)> {
    let entries = match fs::read_dir("mods") {
        Ok(entries) => entries,
        Err(_) => return Vec::new(),
    };

    let mut found = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let is_library = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case(std::env::consts::DLL_EXTENSION));

        if is_library {
            if let Some(name) = path.file_stem().and_then(|name| name.to_str()) {
                found.push((name.to_owned(), path));
            }
        }
    }

    found.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    found
}

fn parse_disabled(contents: &str) -> Vec<String> {
    let mut names: Vec<String> = contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect();
    names.sort();
    names.dedup();
    names
}

fn disabled_mods() -> Vec<String> {
    fs::read_to_string(DISABLED_FILE)
        .map(|contents| parse_disabled(&contents))
        .unwrap_or_default()
}

fn save_disabled_mods(disabled: &[String]) -> Result<(), std::io::Error> {
    fs::create_dir_all("mods")?;
    let mut names = disabled.to_vec();
    names.sort();
    names.dedup();

    let temporary = format!("{DISABLED_FILE}.tmp");
    let contents = if names.is_empty() {
        String::new()
    } else {
        format!("{}\n", names.join("\n"))
    };
    fs::write(&temporary, contents)?;

    match fs::rename(&temporary, DISABLED_FILE) {
        Ok(()) => Ok(()),
        Err(first_error) => {
            // Windows does not replace an existing destination during rename.
            if Path::new(DISABLED_FILE).exists() {
                fs::remove_file(DISABLED_FILE)?;
                fs::rename(&temporary, DISABLED_FILE)
            } else {
                Err(first_error)
            }
        }
    }
}

/// Copy text to an MRE-owned output buffer without splitting a UTF-8 character.
unsafe fn write_text(text: &str, out: *mut u8, cap: usize) -> usize {
    if out.is_null() || cap == 0 {
        return 0;
    }

    let mut length = text.len().min(cap);
    while !text.is_char_boundary(length) {
        length -= 1;
    }

    // SAFETY: the MRE extension ABI gives us a writable buffer of `cap` bytes.
    unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), out, length) };
    length
}

extern "C" fn menu_button(
    _user: *mut c_void,
    _index: usize,
    out: *mut u8,
    cap: usize,
) -> usize {
    // SAFETY: MRE supplies the output buffer.
    unsafe { write_text("MODS", out, cap) }
}

extern "C" fn menu_line(
    _user: *mut c_void,
    index: usize,
    out: *mut u8,
    cap: usize,
) -> usize {
    let all_mods = mod_files();
    let disabled = disabled_mods();

    let text = match all_mods.get(index) {
        Some((name, _)) => format!(
            "{name}: {}",
            if disabled.iter().any(|entry| entry == name) {
                "OFF (restart)"
            } else {
                "ON"
            }
        ),
        None if index == 0 && all_mods.is_empty() => "NO MODS".to_owned(),
        None => return 0,
    };

    // SAFETY: MRE supplies the output buffer.
    unsafe { write_text(&text, out, cap) }
}

extern "C" fn menu_click(_user: *mut c_void, index: usize) {
    let Some((name, _)) = mod_files().into_iter().nth(index) else {
        return;
    };

    let mut disabled = disabled_mods();
    if let Some(position) = disabled.iter().position(|entry| entry == &name) {
        disabled.remove(position);
    } else {
        disabled.push(name.clone());
    }

    match save_disabled_mods(&disabled) {
        Ok(()) => eprintln!("[NexusLoad] {name}: настройка сохранена. Перезапусти игру."),
        Err(error) => eprintln!("[NexusLoad] не удалось сохранить {DISABLED_FILE}: {error}"),
    }
}

fn valid_delta_time(dt: f32) -> f32 {
    if dt.is_finite() {
        dt.max(0.0)
    } else {
        0.0
    }
}

extern "C" fn mod_tick(_user: *mut c_void, host: *const Host, dt: f32) {
    if host.is_null() {
        eprintln!("[NexusLoad] MRE передала null Host в tick callback.");
        return;
    }

    let Ok(mut mods) = MODS.lock() else {
        eprintln!("[NexusLoad] не удалось получить блокировку списка модов.");
        return;
    };

    let dt = valid_delta_time(dt);
    for current in mods.iter_mut() {
        // SAFETY: MRE owns Host and keeps it valid until this callback returns.
        unsafe {
            if let Some(init) = current.init.take() {
                init(host);
            }
            if let Some(tick) = current.tick {
                tick(host, dt);
            }
        }
    }
}

extern "C" fn mod_event(
    _user: *mut c_void,
    host: *const Host,
    kind: u32,
    x: i32,
    y: i32,
    z: i32,
    block: u8,
) {
    if host.is_null() {
        eprintln!("[NexusLoad] MRE передала null Host в event callback.");
        return;
    }

    let Ok(mods) = MODS.lock() else {
        eprintln!("[NexusLoad] не удалось получить блокировку списка модов.");
        return;
    };

    for callback in mods.iter().filter_map(|current| current.event) {
        // SAFETY: MRE owns Host and keeps it valid until this callback returns.
        unsafe { callback(host, kind, x, y, z, block) };
    }
}

/// # Safety
/// Loads native code from the user's mods directory. Only use trusted plugins.
unsafe fn open_mod(path: &Path) -> Result<LoadedMod, String> {
    let absolute = std::path::absolute(path)
        .map_err(|error| format!("{}: {error}", path.display()))?;

    // SAFETY: native plugins are an intentional part of this modloader.
    let library = unsafe { libloading::Library::new(&absolute) }
        .map_err(|error| format!("не удалось открыть {}: {error}", path.display()))?;

    // SAFETY: this required export is part of NexusLoad ABI v{ABI}.
    let abi: libloading::Symbol<AbiFn> = unsafe { library.get(b"nexus_abi") }
        .map_err(|error| format!("нет обязательного экспорта nexus_abi: {error}"))?;
    // SAFETY: nexus_abi has no parameters and returns the version as u32.
    let actual_abi = unsafe { abi() };

    if actual_abi != ABI {
        return Err(format!(
            "несовместимый ABI: мод использует {actual_abi}, загрузчик ожидает {ABI}"
        ));
    }

    // SAFETY: optional exports are copied while the Library remains stored in LoadedMod.
    let init = unsafe { library.get::<InitFn>(b"nexus_init") }
        .ok()
        .map(|symbol| *symbol);
    let tick = unsafe { library.get::<TickFn>(b"nexus_tick") }
        .ok()
        .map(|symbol| *symbol);
    let event = unsafe { library.get::<EventFn>(b"nexus_event") }
        .ok()
        .map(|symbol| *symbol);

    let name = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("unknown")
        .to_owned();

    Ok(LoadedMod {
        name,
        init,
        tick,
        event,
        _library: library,
    })
}

fn load_mods() -> Result<(), String> {
    fs::create_dir_all("mods").map_err(|error| format!("mods/: {error}"))?;
    let disabled = disabled_mods();

    for (name, path) in mod_files() {
        if disabled.iter().any(|entry| entry == &name) {
            println!("[NexusLoad] мод отключён: {name}");
            continue;
        }

        // SAFETY: the user placed this native library in mods/.
        match unsafe { open_mod(&path) } {
            Ok(plugin) => {
                println!("[NexusLoad] мод загружен: {}", plugin.name);
                MODS.lock()
                    .map_err(|_| "повреждена блокировка списка модов")?
                    .push(plugin);
            }
            Err(error) => eprintln!("[NexusLoad] {name}: {error}"),
        }
    }

    let total = MODS
        .lock()
        .map_err(|_| "повреждена блокировка списка модов")?
        .len();
    println!("[NexusLoad] активных модов: {total}");
    Ok(())
}

fn run(game_path: &str) -> Result<i32, String> {
    let path = Path::new(game_path);
    if !path.is_file() {
        return Err(format!("файл игровой библиотеки не найден: {}", path.display()));
    }

    // Keep this handle alive until mre_main returns.
    // SAFETY: mre-run provides the MRE native library's absolute path.
    let game = unsafe { libloading::Library::new(path) }
        .map_err(|error| format!("не удалось открыть DLL игры '{}': {error}", path.display()))?;

    // SAFETY: the export and signature are defined by MRE's mc-api crate.
    let extend: libloading::Symbol<ExtendFn> = unsafe { game.get(b"mre_extend") }
        .map_err(|error| {
            format!(
                "MRE DLL не экспортирует mre_extend ({error}).\n\
                 Проверь pub use extension::mre_extend в crates/client/src/lib.rs\n\
                 и пересобери MRE."
            )
        })?;

    // Resolve mre_main before registering the extension. This avoids leaving
    // a partially registered callback if the game DLL is incompatible.
    // SAFETY: mre_main is MRE's documented C entry point.
    let main: libloading::Symbol<MainFn> = unsafe { game.get(b"mre_main") }
        .map_err(|error| format!("MRE DLL не экспортирует mre_main: {error}"))?;

    load_mods()?;

    let extension = Extension {
        abi: ABI,
        user: std::ptr::null_mut(),
        button: menu_button,
        line: menu_line,
        click: menu_click,
        tick: mod_tick,
        event: mod_event,
    };

    // SAFETY: callbacks are static functions in this library and remain valid.
    if !unsafe { extend(&extension) } {
        return Err(format!(
            "MRE отклонила расширение: ABI должен быть {ABI}, либо расширение уже зарегистрировано"
        ));
    }
    println!("[NexusLoad] расширение зарегистрировано в MRE");

    // SAFETY: mre_main is MRE's documented C entry point.
    Ok(main())
}

/// Entry point called by mre-run profiles.
///
/// # Safety
/// `path` must point to `len` bytes of readable UTF-8 provided by mre-run.
#[no_mangle]
pub unsafe extern "C" fn loader_main(path: *const u8, len: usize) -> i32 {
    if path.is_null() || len == 0 || len > 32_768 {
        eprintln!("[NexusLoad] некорректный путь к DLL игры");
        return 1;
    }

    // SAFETY: guaranteed by mre-run's loader_main contract.
    let bytes = unsafe { std::slice::from_raw_parts(path, len) };
    let game_path = match std::str::from_utf8(bytes) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("[NexusLoad] путь к DLL игры не является UTF-8: {error}");
            return 1;
        }
    };

    match std::panic::catch_unwind(|| run(game_path)) {
        Ok(Ok(code)) => code,
        Ok(Err(error)) => {
            eprintln!("[NexusLoad] {error}");
            1
        }
        Err(_) => {
            eprintln!("[NexusLoad] внутренняя ошибка загрузчика (panic)");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_output_never_splits_utf8() {
        let text = "ёж";
        let mut output = [0_u8; 1];
        let length = unsafe { write_text(text, output.as_mut_ptr(), output.len()) };
        assert_eq!(length, 0);
    }

    #[test]
    fn text_output_keeps_complete_utf8_characters() {
        let text = "ёж";
        let mut output = [0_u8; 3];
        let length = unsafe { write_text(text, output.as_mut_ptr(), output.len()) };
        assert_eq!(std::str::from_utf8(&output[..length]).unwrap(), "ё");
    }

    #[test]
    fn disabled_file_parser_ignores_comments_and_duplicates() {
        assert_eq!(
            parse_disabled("# generated\nalpha\n\nbeta\nalpha\n"),
            vec!["alpha".to_owned(), "beta".to_owned()]
        );
    }

    #[test]
    fn invalid_delta_time_is_sanitized() {
        assert_eq!(valid_delta_time(f32::NAN), 0.0);
        assert_eq!(valid_delta_time(f32::INFINITY), 0.0);
        assert_eq!(valid_delta_time(-1.0), 0.0);
        assert_eq!(valid_delta_time(0.05), 0.05);
    }
}
