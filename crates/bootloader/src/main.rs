#![no_std]
#![no_main]

#[unsafe(no_mangle)]
pub extern "efiapi" fn efi_main(
    _image_handle: usize,
    _system_table: *mut core::ffi::c_void,
) -> usize {
    0
}
