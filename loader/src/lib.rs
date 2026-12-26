//! NexusLoad: загрузчик модов. Игра о нём не знает, она загружает его как любую библиотеку.
//! Мод это cdylib в mods/ с функциями `nexus_abi`, `nexus_init`, `nexus_tick`, `nexus_event`.
use mc_modapi::{AbiFn, EventFn, Host, LoadFn, TickFn, ABI};
use std::sync::Mutex;

struct Mod {
    tick: Option<TickFn>,
    event: Option<EventFn>,
    _handle: libloading::Library,
}

static MODS: Mutex<Vec<Mod>> = Mutex::new(Vec::new());

/// # Safety
/// Выполняет код мода, который пользователь положил в mods/. `host` должен быть действителен.
unsafe fn open(path: &std::path::Path, host: *const Host) -> Result<Mod, Box<dyn std::error::Error>> {
    let handle = libloading::Library::new(std::path::absolute(path)?)?;
    let abi: libloading::Symbol<AbiFn> = handle.get(b"nexus_abi")?;
    if abi() != ABI {
        return Err("мод собран для другой версии".into());
    }
    if let Ok(init) = handle.get::<LoadFn>(b"nexus_init") {
        init(host);
    }
    let tick = handle.get::<TickFn>(b"nexus_tick").ok().map(|s| *s);
    let event = handle.get::<EventFn>(b"nexus_event").ok().map(|s| *s);
    Ok(Mod { tick, event, _handle: handle })
}

#[no_mangle]
pub extern "C" fn mre_library_abi() -> u32 {
    ABI
}

/// # Safety
/// Вызывается игрой с действительным `host`.
#[no_mangle]
pub unsafe extern "C" fn mre_library_load(host: *const Host) {
    let Ok(mut mods) = MODS.lock() else { return };
    let files = std::fs::read_dir("mods").into_iter().flatten().flatten().map(|e| e.path());
    for path in files.filter(|p| p.extension().is_some_and(|x| x == std::env::consts::DLL_EXTENSION)) {
        match open(&path, host) {
            Ok(module) => {
                println!("[NexusLoad] мод загружен: {}", path.display());
                mods.push(module);
            }
            Err(e) => eprintln!("[NexusLoad] {}: {e}", path.display()),
        }
    }
    println!("[NexusLoad] модов: {}", mods.len());
}

/// # Safety
/// Вызывается игрой с действительным `host`.
#[no_mangle]
pub unsafe extern "C" fn mre_library_tick(host: *const Host, dt: f32) {
    let Ok(mods) = MODS.lock() else { return };
    for tick in mods.iter().filter_map(|m| m.tick) {
        tick(host, dt);
    }
}

/// # Safety
/// Вызывается игрой с действительным `host`.
#[no_mangle]
pub unsafe extern "C" fn mre_library_event(host: *const Host, kind: u32, x: i32, y: i32, z: i32, block: u8) {
    let Ok(mods) = MODS.lock() else { return };
    for event in mods.iter().filter_map(|m| m.event) {
        event(host, kind, x, y, z, block);
    }
}
