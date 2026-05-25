// ServerStats is split into sections by owning subsystem. Each writer can
// only mutate its own section, which structurally prevents one writer from
// clobbering fields it doesn't own (the bug the old flat `publish()` had).

use std::collections::HashMap;
use std::sync::RwLock;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

pub static RECENTER_REQUEST: AtomicBool = AtomicBool::new(false);
pub static RECALIBRATE_REQUEST: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Debug, Default)]
pub struct ServerSection {
    pub subscribers: usize,
    pub requests_per_sec: f32,
    pub samples_per_sec: f32,
    pub packets_per_sec: f32,
    pub server_id: u32,
    pub bound_port: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct MotionSection {
    pub last_gyro_dps: [f32; 3],
    pub last_accel_g: [f32; 3],
    pub orientation: [f32; 4],
}

impl Default for MotionSection {
    fn default() -> Self {
        Self {
            last_gyro_dps: [0.0; 3],
            last_accel_g: [0.0; 3],
            orientation: [1.0, 0.0, 0.0, 0.0],
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CalibrationSection {
    pub steady: bool,
    pub confidence: f32,
}

#[derive(Clone, Debug, Default)]
pub struct ServerStats {
    pub server: ServerSection,
    pub motion: [MotionSection; 4],
    pub calibration: [CalibrationSection; 4],
    pub active_serials: [Option<String>; 4],
}

static LIVE: RwLock<ServerStats> = RwLock::new(ServerStats {
    server: ServerSection {
        subscribers: 0,
        requests_per_sec: 0.0,
        samples_per_sec: 0.0,
        packets_per_sec: 0.0,
        server_id: 0,
        bound_port: 0,
    },
    motion: [
        MotionSection {
            last_gyro_dps: [0.0; 3],
            last_accel_g: [0.0; 3],
            orientation: [1.0, 0.0, 0.0, 0.0],
        },
        MotionSection {
            last_gyro_dps: [0.0; 3],
            last_accel_g: [0.0; 3],
            orientation: [1.0, 0.0, 0.0, 0.0],
        },
        MotionSection {
            last_gyro_dps: [0.0; 3],
            last_accel_g: [0.0; 3],
            orientation: [1.0, 0.0, 0.0, 0.0],
        },
        MotionSection {
            last_gyro_dps: [0.0; 3],
            last_accel_g: [0.0; 3],
            orientation: [1.0, 0.0, 0.0, 0.0],
        },
    ],
    calibration: [
        CalibrationSection {
            steady: false,
            confidence: 0.0,
        },
        CalibrationSection {
            steady: false,
            confidence: 0.0,
        },
        CalibrationSection {
            steady: false,
            confidence: 0.0,
        },
        CalibrationSection {
            steady: false,
            confidence: 0.0,
        },
    ],
    active_serials: [None, None, None, None],
});

pub fn snapshot() -> ServerStats {
    LIVE.read().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn publish_server(s: ServerSection) {
    LIVE.write().unwrap_or_else(|e| e.into_inner()).server = s;
}

pub fn publish_motion(slot_id: usize, m: MotionSection) {
    if slot_id < 4 {
        LIVE.write().unwrap_or_else(|e| e.into_inner()).motion[slot_id] = m;
    }
}

pub fn publish_calibration(slot_id: usize, c: CalibrationSection) {
    if slot_id < 4 {
        LIVE.write().unwrap_or_else(|e| e.into_inner()).calibration[slot_id] = c;
    }
}

pub fn publish_active_serials(serials: [Option<String>; 4]) {
    LIVE.write()
        .unwrap_or_else(|e| e.into_inner())
        .active_serials = serials;
}

static ACTIVITY: RwLock<Option<HashMap<String, Instant>>> = RwLock::new(None);

pub fn mark_active(serial: &str) {
    if let Ok(mut lock) = ACTIVITY.write() {
        if lock.is_none() {
            *lock = Some(HashMap::new());
        }
        if let Some(map) = lock.as_mut() {
            map.insert(serial.to_string(), Instant::now());
        }
    }
}

pub fn get_last_active(serial: &str) -> Option<Instant> {
    if let Ok(lock) = ACTIVITY.read()
        && let Some(map) = lock.as_ref()
    {
        return map.get(serial).copied();
    }
    None
}
