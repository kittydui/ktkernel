#![no_std]
#![no_main]

pub mod arch;

use {
    core::panic::PanicInfo,
    shared::{boot_info::BootInfo, logger},
};

pub fn kernel_main(_boot_info: *const BootInfo) {
    logger::init().expect("Failed to initialize logger");

    log::info!("Kernel started");

    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
pub fn panic_handler(info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
