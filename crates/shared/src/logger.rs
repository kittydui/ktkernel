use core::{
    fmt::{self, Write},
    hint::spin_loop,
    sync::atomic::{AtomicBool, Ordering},
};

use log::{LevelFilter, Log, Metadata, Record};

use crate::serial::{COM1_PORT, Serial};

struct SpinLock {
    locked: AtomicBool,
}

impl SpinLock {
    const fn new() -> Self {
        Self {
            locked: AtomicBool::new(false),
        }
    }

    fn lock(&self) -> SpinGuard<'_> {
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            spin_loop();
        }

        SpinGuard { lock: self }
    }
}

struct SpinGuard<'a> {
    lock: &'a SpinLock,
}

impl Drop for SpinGuard<'_> {
    fn drop(&mut self) {
        self.lock.locked.store(false, Ordering::Release);
    }
}

struct SerialWriter<'a> {
    serial: &'a Serial,
}

impl Write for SerialWriter<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            if byte == b'\n' {
                self.serial.write_char(b'\r');
            }

            self.serial.write_char(byte);
        }

        Ok(())
    }
}

pub struct SerialLogger {
    port: u16,
    level: LevelFilter,
    lock: SpinLock,
}

impl SerialLogger {
    const fn new(port: u16, level: LevelFilter) -> Self {
        Self {
            port,
            level,
            lock: SpinLock::new(),
        }
    }
}

impl Log for SerialLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.level
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) {
            return;
        }

        let _guard = self.lock.lock();

        let serial = Serial {
            serial_port: self.port,
        };

        let mut writer = SerialWriter { serial: &serial };

        let file = record
            .file()
            .map(|path| path.rsplit(['/', '\\']).next().unwrap_or(path))
            .unwrap_or("unknown");

        let line = record.line().unwrap_or(0);

        let _ = writeln!(
            writer,
            "[{} :: {} :: {}:{}]: {}",
            record.level(),
            record.target(),
            file,
            line,
            record.args()
        );
    }

    fn flush(&self) {}
}

static LOGGER: SerialLogger = SerialLogger::new(COM1_PORT, LevelFilter::Trace);

pub fn init() -> Result<(), &'static str> {
    if Serial::new(COM1_PORT).is_none() {
        return Err("Failed to initialize COM1");
    }

    log::set_logger(&LOGGER).map_err(|_| "Logger has already been initialized")?;

    log::set_max_level(LevelFilter::Trace);

    Ok(())
}
