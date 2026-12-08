//! Opt-in, sandboxed Dev Tools commands. Gameplay commands are only queued:
//! native handlers/player pointers have not been verified for this build.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{fs::OpenOptions, io::Write};
use std::thread;
use std::time::Duration;

use mlua::{Function, Lua, RegistryKey, Table, Value};

const QUEUE_CAPACITY: usize = 64;
const COMMANDS_PER_TICK: usize = 32;
const MAX_MODEL_LEN: usize = 64;
const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";
const LOCAL_PLAYER_RVA: usize = 0x0ab5_6e38;
const PED_COMP_STRIDE_RVA: usize = 0x0abb_eecc;
const PED_COMP_MAP_RVA: usize = 0x0abb_eed8;
const PED_COMP_POOLS_RVA: usize = 0x0abb_eee8;
const PLAYER_DUMP_SIZE: usize = 0x400;

#[derive(Clone, Debug)]
pub struct MenuItem {
    pub id: String,
    pub category: String,
    pub label: String,
}

/// Typed requests from Lua and the F10 page. Game actions remain inert until
/// this title build's native dispatch path has been verified.
#[derive(Clone, Debug)]
pub enum DevToolsCommand {
    SpawnVehicle {
        model: String,
    },
    SetWantedLevel(u8),
    RemoveAllClothes,
    ResetDefaultClothes,
    SetComponent {
        slot: u8,
        drawable: u16,
        texture: u8,
    },
    ToggleGodMode(bool),
    AddMoney(i64),
    ReloadLuaScript,
    DumpLocalPlayer,
    ActivateLuaItem(String),
    TogglePerformanceOverlay,
}

enum WorkerMessage {
    Reload,
    RunItem(String),
    WritePlayerDump(PlayerSnapshot),
}

#[derive(Clone, Debug)]
struct PlayerSnapshot {
    image_base: usize,
    player: usize,
    handle: u32,
    comp_stride: u32,
    comp_map: usize,
    comp_pools: usize,
    bytes: [u8; PLAYER_DUMP_SIZE],
}

struct Runtime {
    rx: Mutex<Receiver<DevToolsCommand>>,
    tx: SyncSender<DevToolsCommand>,
    worker: SyncSender<WorkerMessage>,
    items: Arc<RwLock<Vec<MenuItem>>>,
    status: Arc<RwLock<String>>,
}

static ENABLED: OnceLock<bool> = OnceLock::new();
static TITLE_IMAGE_BASE: AtomicUsize = AtomicUsize::new(0);
static RUNTIME: OnceLock<Runtime> = OnceLock::new();

/// Runtime gate. When unset, no worker, Lua VM, file polling, or queue exists.
/// Enables build-specific reads only for the verified 1.0.2.1 image.
pub fn configure_title_build(blake3_hex: &str, image_base: usize) -> bool {
    if !enabled() || !blake3_hex.starts_with(BUILD_1_0_2_1) || image_base == 0 {
        return false;
    }
    TITLE_IMAGE_BASE.store(image_base, Ordering::Release);
    true
}

pub fn enabled() -> bool {
    *ENABLED.get_or_init(|| std::env::var("LARP_DEVTOOLS").is_ok_and(|v| v.trim() == "1"))
}

fn runtime() -> Option<&'static Runtime> {
    if !enabled() {
        return None;
    }
    Some(RUNTIME.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel(QUEUE_CAPACITY);
        let (worker, worker_rx) = mpsc::sync_channel(QUEUE_CAPACITY);
        let items = Arc::new(RwLock::new(Vec::new()));
        let status = Arc::new(RwLock::new("Lua script starting…".to_owned()));
        let worker_items = Arc::clone(&items);
        let worker_status = Arc::clone(&status);
        let command_tx = tx.clone();
        let _ = thread::Builder::new()
            .name("duval-devtools-lua".to_owned())
            .spawn(move || lua_worker(worker_rx, command_tx, worker_items, worker_status));
        Runtime {
            rx: Mutex::new(rx),
            tx,
            worker,
            items,
            status,
        }
    }))
}

/// Submit a bounded request without waiting on the game or Lua worker thread.
pub fn submit(command: DevToolsCommand) -> bool {
    let Some(rt) = runtime() else { return false };
    match rt.tx.try_send(command) {
        Ok(()) => true,
        Err(TrySendError::Full(_)) => {
            set_status(&rt.status, "Command queue full; try again shortly.");
            false
        }
        Err(TrySendError::Disconnected(_)) => {
            set_status(&rt.status, "Dev Tools command queue is unavailable.");
            false
        }
    }
}

pub fn menu_items() -> Vec<MenuItem> {
    runtime()
        .and_then(|rt| rt.items.read().ok().map(|items| items.clone()))
        .unwrap_or_default()
}

pub fn status() -> String {
    runtime()
        .and_then(|rt| rt.status.read().ok().map(|s| s.clone()))
        .unwrap_or_else(|| "Set LARP_DEVTOOLS=1 to enable.".to_owned())
}

fn set_status(status: &RwLock<String>, value: impl Into<String>) {
    if let Ok(mut current) = status.write() {
        *current = value.into();
    }
}

/// Runs only from `frame_game_state_ingame_tick_q` on the title update thread.
/// Queue draining is bounded; there are no title-native calls or guest-memory
/// accesses here until the per-build native dispatch addresses are verified.
pub fn tick() {
    let Some(rt) = runtime() else { return };
    let rx = rt.rx.lock().unwrap_or_else(|e| e.into_inner());
    for _ in 0..COMMANDS_PER_TICK {
        let command = match rx.try_recv() {
            Ok(command) => command,
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
        };
        match command {
            DevToolsCommand::SpawnVehicle { model } => {
                announce(rt, format!("Queued: Spawn {model} [pending native RVA]"))
            }
            DevToolsCommand::SetWantedLevel(stars) => announce(
                rt,
                format!("Queued: Wanted level {} [pending native RVA]", stars.min(6)),
            ),
            DevToolsCommand::RemoveAllClothes => {
                announce(rt, "Queued: Remove clothes [pending native RVA]")
            }
            DevToolsCommand::ResetDefaultClothes => {
                announce(rt, "Queued: Reset clothes [pending native RVA]")
            }
            DevToolsCommand::SetComponent {
                slot,
                drawable,
                texture,
            } => {
                announce(
                    rt,
                    format!(
                        "Queued: Clothing slot {slot}, drawable {drawable}, texture {texture} [pending native RVA]"
                    ),
                );
            }
            DevToolsCommand::ToggleGodMode(enabled) => announce(
                rt,
                format!(
                    "Queued: God Mode {} [pending native RVA]",
                    if enabled { "on" } else { "off" }
                ),
            ),
            DevToolsCommand::AddMoney(amount) => {
                announce(rt, format!("Queued: Add ${amount} [pending native RVA]"))
            }
            DevToolsCommand::DumpLocalPlayer => {
                let base = TITLE_IMAGE_BASE.load(Ordering::Acquire);
                match read_player_snapshot(base) {
                    Ok(snapshot) => {
                        let message = format!(
                            "LocalPlayer {:#x}, handle {}; read-only dump queued.",
                            snapshot.player, snapshot.handle
                        );
                        match rt.worker.try_send(WorkerMessage::WritePlayerDump(snapshot)) {
                            Ok(()) => announce(rt, message),
                            Err(_) => announce(rt, "Dev Tools worker busy; dump not queued."),
                        }
                    }
                    Err(error) => announce(rt, format!("LocalPlayer inspection unavailable: {error}")),
                }
            }
            DevToolsCommand::ReloadLuaScript => match rt.worker.try_send(WorkerMessage::Reload) {
                Ok(()) => set_status(&rt.status, "Lua reload queued."),
                Err(_) => set_status(&rt.status, "Lua worker is busy; reload not queued."),
            },
            DevToolsCommand::ActivateLuaItem(id) => {
                match rt.worker.try_send(WorkerMessage::RunItem(id)) {
                    Ok(()) => set_status(&rt.status, "Running Dev Tools item…"),
                    Err(_) => set_status(&rt.status, "Lua worker is busy; action not queued."),
                }
            }
            DevToolsCommand::TogglePerformanceOverlay => larp_gpu::overlay::perf::toggle(),
        }
    }
}

fn announce(rt: &Runtime, message: impl Into<String>) {
    let message = message.into();
    tracing::info!("devtools: {message}");
    set_status(&rt.status, message);
}

fn script_path() -> PathBuf {
    if let Some(path) = std::env::var_os("LARP_DEVTOOLS_SCRIPT") {
        return PathBuf::from(path);
    }
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        candidates.push(parent.join("scripts/duval_devtools.lua"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("scripts/duval_devtools.lua"));
    }
    candidates.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/duval_devtools.lua"));
    candidates
        .into_iter()
        .find(|path| path.is_file())
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/duval_devtools.lua")
        })
}

fn lua_worker(
    rx: Receiver<WorkerMessage>,
    commands: SyncSender<DevToolsCommand>,
    items: Arc<RwLock<Vec<MenuItem>>>,
    status: Arc<RwLock<String>>,
) {
    let path = script_path();
    let mut stamp = None;
    let mut lua: Option<Lua> = None;
    let mut actions: HashMap<String, RegistryKey> = HashMap::new();
    loop {
        match rx.recv_timeout(Duration::from_millis(400)) {
            Ok(WorkerMessage::Reload) => stamp = None,
            Ok(WorkerMessage::WritePlayerDump(snapshot)) => match write_player_dump(&snapshot) {
                Ok(path) => set_status(&status, format!("Read-only player dump saved to {}.", path.display())),
                Err(error) => set_status(&status, format!("Could not write player dump: {error}")),
            },
            Ok(WorkerMessage::RunItem(id)) => {
                if let Some(vm) = lua.as_ref() {
                    if let Some(key) = actions.get(&id) {
                        match vm
                            .registry_value::<Function>(key)
                            .and_then(|f| f.call::<()>(()))
                        {
                            Ok(()) => set_status(
                                &status,
                                "Action queued; game-native actions await verified addresses.",
                            ),
                            Err(error) => set_status(&status, format!("Lua item failed: {error}")),
                        }
                    }
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        if modified.is_none() || modified == stamp {
            continue;
        }
        match load_lua(&path, &commands) {
            Ok((next_lua, next_actions, next_items)) => {
                stamp = modified;
                lua = Some(next_lua);
                actions = next_actions;
                if let Ok(mut current) = items.write() {
                    *current = next_items;
                }
                set_status(
                    &status,
                    format!(
                        "Loaded {} Dev Tools items from {}.",
                        actions.len(),
                        path.display()
                    ),
                );
                tracing::info!(count = actions.len(), path = %path.display(), "devtools: Lua script loaded");
            }
            Err(error) => {
                stamp = modified;
                set_status(&status, format!("Lua load failed: {error}"));
                tracing::warn!(path = %path.display(), %error, "devtools: Lua script not loaded");
            }
        }
    }
}

fn load_lua(
    path: &Path,
    commands: &SyncSender<DevToolsCommand>,
) -> Result<(Lua, HashMap<String, RegistryKey>, Vec<MenuItem>), String> {
    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let lua = Lua::new();
    let globals = lua.globals();
    for name in [
        "io", "os", "package", "debug", "require", "loadfile", "dofile",
    ] {
        globals.set(name, Value::Nil).map_err(|e| e.to_string())?;
    }
    let pending: Arc<Mutex<Vec<(MenuItem, RegistryKey)>>> = Arc::new(Mutex::new(Vec::new()));
    let mut duval = lua.create_table().map_err(|e| e.to_string())?;

    let item_records = Arc::clone(&pending);
    duval
        .set(
            "register_item",
            lua.create_function(
                move |lua, (category, label, callback): (String, String, Function)| {
                    let category = clean_label(category, 28)?;
                    let label = clean_label(label, 56)?;
                    let mut entries = item_records.lock().unwrap_or_else(|e| e.into_inner());
                    if entries.len() >= 128 {
                        return Err(mlua::Error::RuntimeError(
                            "Dev Tools item limit (128) reached".to_owned(),
                        ));
                    }
                    let id = format!("lua-{}", entries.len() + 1);
                    let key = lua.create_registry_value(callback)?;
                    entries.push((
                        MenuItem {
                            id,
                            category,
                            label,
                        },
                        key,
                    ));
                    Ok(())
                },
            )
            .map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;

    bind_noarg_command(
        &lua,
        &mut duval,
        "dump_local_player",
        commands,
        DevToolsCommand::DumpLocalPlayer,
    )?;
    bind_string_command(&lua, &mut duval, "spawn_vehicle", commands, |model| {
        if valid_model(&model) {
            Ok(DevToolsCommand::SpawnVehicle { model })
        } else {
            Err(
                "invalid model name (expected 1–64 ASCII letters, digits, or underscore)"
                    .to_owned(),
            )
        }
    })?;
    bind_integer_command(&lua, &mut duval, "set_wanted", commands, |stars| {
        DevToolsCommand::SetWantedLevel(stars.clamp(0, 6) as u8)
    })?;
    bind_noarg_command(
        &lua,
        &mut duval,
        "remove_clothes",
        commands,
        DevToolsCommand::RemoveAllClothes,
    )?;
    bind_noarg_command(
        &lua,
        &mut duval,
        "reset_clothes",
        commands,
        DevToolsCommand::ResetDefaultClothes,
    )?;
    bind_clothes_command(&lua, &mut duval, commands)?;
    duval
        .set(
            "add_money",
            lua.create_function({
                let commands = commands.clone();
                move |_, amount: i64| {
                    enqueue(
                        &commands,
                        DevToolsCommand::AddMoney(amount.clamp(-100_000_000, 100_000_000)),
                    )
                }
            })
            .map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
    duval
        .set(
            "set_god_mode",
            lua.create_function({
                let commands = commands.clone();
                move |_, enabled: bool| enqueue(&commands, DevToolsCommand::ToggleGodMode(enabled))
            })
            .map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
    duval
        .set(
            "toggle_performance_overlay",
            lua.create_function({
                let commands = commands.clone();
                move |_, ()| enqueue(&commands, DevToolsCommand::TogglePerformanceOverlay)
            })
            .map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
    globals.set("duval", duval).map_err(|e| e.to_string())?;
    lua.load(&source)
        .set_name(path.to_string_lossy())
        .exec()
        .map_err(|e| e.to_string())?;

    let entries = std::mem::take(&mut *pending.lock().unwrap_or_else(|e| e.into_inner()));
    let mut actions = HashMap::new();
    let mut menu_items = Vec::new();
    for (item, callback) in entries {
        actions.insert(item.id.clone(), callback);
        menu_items.push(item);
    }
    Ok((lua, actions, menu_items))
}

fn read_player_snapshot(image_base: usize) -> Result<PlayerSnapshot, String> {
    if image_base == 0 {
        return Err("title build is not verified or mapped".to_owned());
    }
    let player_global = image_base.checked_add(LOCAL_PLAYER_RVA).ok_or("global address overflow")?;
    let mut pointer = [0u8; std::mem::size_of::<usize>()];
    read_process_memory(player_global, &mut pointer)?;
    let player = usize::from_le_bytes(pointer);
    if player < 0x1_0000 || player >> 47 != 0 || player & 7 != 0 {
        return Err(format!("invalid LocalPlayer pointer {player:#x}"));
    }
    let mut handle_bytes = [0u8; 4];
    read_process_memory(player.checked_add(0x9c).ok_or("handle address overflow")?, &mut handle_bytes)?;
    let mut stride_bytes = [0u8; 4];
    read_process_memory(image_base.checked_add(PED_COMP_STRIDE_RVA).ok_or("stride address overflow")?, &mut stride_bytes)?;
    let mut map_bytes = [0u8; std::mem::size_of::<usize>()];
    read_process_memory(image_base.checked_add(PED_COMP_MAP_RVA).ok_or("map address overflow")?, &mut map_bytes)?;
    let mut pools_bytes = [0u8; std::mem::size_of::<usize>()];
    read_process_memory(image_base.checked_add(PED_COMP_POOLS_RVA).ok_or("pools address overflow")?, &mut pools_bytes)?;
    let mut bytes = [0u8; PLAYER_DUMP_SIZE];
    read_process_memory(player, &mut bytes)?;
    Ok(PlayerSnapshot {
        image_base, player, handle: u32::from_le_bytes(handle_bytes),
        comp_stride: u32::from_le_bytes(stride_bytes),
        comp_map: usize::from_le_bytes(map_bytes),
        comp_pools: usize::from_le_bytes(pools_bytes), bytes,
    })
}

#[cfg(windows)]
fn read_process_memory(address: usize, destination: &mut [u8]) -> Result<(), String> {
    use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
    use windows_sys::Win32::System::Memory::{
        VirtualQuery, MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_EXECUTE_READ,
        PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_READONLY,
        PAGE_READWRITE, PAGE_WRITECOPY,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    if destination.is_empty() || address < 0x1_0000 || address >> 47 != 0 {
        return Err(format!("invalid read range at {address:#x}"));
    }
    let end = address.checked_add(destination.len()).ok_or("read range overflow")?;
    let mut info = std::mem::MaybeUninit::<MEMORY_BASIC_INFORMATION>::zeroed();
    let queried = unsafe { VirtualQuery(address as *const _, info.as_mut_ptr(), std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) };
    if queried == 0 { return Err(format!("VirtualQuery failed at {address:#x}")); }
    let info = unsafe { info.assume_init() };
    let region_start = info.BaseAddress as usize;
    let region_end = region_start.checked_add(info.RegionSize).ok_or("region overflow")?;
    let protection = info.Protect & 0xff;
    let readable = matches!(protection, PAGE_READONLY | PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY);
    if info.State != MEM_COMMIT || info.Protect & PAGE_GUARD != 0 || !readable || address < region_start || end > region_end {
        return Err(format!("address range {address:#x}..{end:#x} is not wholly committed/readable"));
    }
    let mut copied = 0usize;
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), address as *const _, destination.as_mut_ptr().cast(), destination.len(), &mut copied) };
    if ok == 0 || copied != destination.len() {
        return Err(format!("ReadProcessMemory failed at {address:#x} ({copied}/{} bytes)", destination.len()));
    }
    Ok(())
}

#[cfg(not(windows))]
fn read_process_memory(address: usize, _destination: &mut [u8]) -> Result<(), String> {
    Err(format!("title memory inspection is Windows-only ({address:#x})"))
}

fn write_player_dump(snapshot: &PlayerSnapshot) -> std::io::Result<PathBuf> {
    let path = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("duval_devtools.log")))
        .unwrap_or_else(|| PathBuf::from("duval_devtools.log"));
    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
    writeln!(file, "\nLocalPlayer read-only snapshot: image={:#x} player={:#x} handle={} size={:#x}", snapshot.image_base, snapshot.player, snapshot.handle, PLAYER_DUMP_SIZE)?;
    writeln!(file, "Ped component tables: stride={} map={:#x} pools={:#x} (semantics not inferred)", snapshot.comp_stride, snapshot.comp_map, snapshot.comp_pools)?;
    writeln!(file, "offset  bytes                              u32          f32")?;
    for (index, bytes) in snapshot.bytes.chunks_exact(4).enumerate() {
        let value = u32::from_le_bytes(bytes.try_into().expect("four-byte chunk"));
        let float = f32::from_bits(value);
        writeln!(file, "+0x{:03X}  {:02X?}  {value:>10}  {float:>14.6}", index * 4, bytes)?;
    }
    Ok(path)
}

fn clean_label(label: String, max: usize) -> mlua::Result<String> {
    let label = label.trim();
    if label.is_empty() || label.chars().count() > max || label.chars().any(char::is_control) {
        return Err(mlua::Error::RuntimeError(
            "item labels must be short, non-empty text".to_owned(),
        ));
    }
    Ok(label.to_owned())
}

fn valid_model(model: &str) -> bool {
    !model.is_empty()
        && model.len() <= MAX_MODEL_LEN
        && model
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn enqueue(commands: &SyncSender<DevToolsCommand>, command: DevToolsCommand) -> mlua::Result<()> {
    commands
        .try_send(command)
        .map_err(|e| mlua::Error::RuntimeError(format!("Dev Tools queue unavailable: {e}")))
}

fn bind_string_command(
    lua: &Lua,
    table: &mut Table,
    name: &'static str,
    commands: &SyncSender<DevToolsCommand>,
    build: impl Fn(String) -> Result<DevToolsCommand, String> + Send + 'static,
) -> Result<(), String> {
    let commands = commands.clone();
    table
        .set(
            name,
            lua.create_function(move |_, value: String| {
                let command = build(value).map_err(mlua::Error::RuntimeError)?;
                enqueue(&commands, command)
            })
            .map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())
}

fn bind_integer_command(
    lua: &Lua,
    table: &mut Table,
    name: &'static str,
    commands: &SyncSender<DevToolsCommand>,
    build: impl Fn(i64) -> DevToolsCommand + Send + 'static,
) -> Result<(), String> {
    let commands = commands.clone();
    table
        .set(
            name,
            lua.create_function(move |_, value: i64| enqueue(&commands, build(value)))
                .map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())
}

fn bind_noarg_command(
    lua: &Lua,
    table: &mut Table,
    name: &'static str,
    commands: &SyncSender<DevToolsCommand>,
    command: DevToolsCommand,
) -> Result<(), String> {
    let commands = commands.clone();
    table
        .set(
            name,
            lua.create_function(move |_, ()| enqueue(&commands, command.clone()))
                .map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())
}

fn bind_clothes_command(
    lua: &Lua,
    table: &mut Table,
    commands: &SyncSender<DevToolsCommand>,
) -> Result<(), String> {
    let commands = commands.clone();
    table
        .set(
            "set_clothes",
            lua.create_function(move |_, (slot, drawable, texture): (i64, i64, i64)| {
                if !(0..=11).contains(&slot)
                    || !(0..=255).contains(&drawable)
                    || !(0..=255).contains(&texture)
                {
                    return Err(mlua::Error::RuntimeError(
                        "clothing values out of supported range".to_owned(),
                    ));
                }
                enqueue(
                    &commands,
                    DevToolsCommand::SetComponent {
                        slot: slot as u8,
                        drawable: drawable as u16,
                        texture: texture as u8,
                    },
                )
            })
            .map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())
}
