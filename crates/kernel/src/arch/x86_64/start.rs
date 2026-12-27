use crate::kernel_main;
use shared::boot_info::BootInfo;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn arch_boot() {
    let boot_info = BootInfo { hhdm_offset: 0 };

    kernel_main(&boot_info);
}
