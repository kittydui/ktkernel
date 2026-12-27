#![no_std]
#![no_main]

use shared::{driver::KtDriver, status::KtStatus};

pub extern "C" fn driver_entry(_driver: *mut KtDriver) -> KtStatus {
    KtStatus::Success
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
