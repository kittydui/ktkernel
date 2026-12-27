use crate::status::KtStatus;

#[repr(C)]
pub struct KtDriver {
    pub dispatch_functions: KtDispatch,
    pub private_data: *mut core::ffi::c_void,
}

#[repr(C)]
pub struct KtDispatch {
    pub shutdown: extern "C" fn(*mut KtDriver),
    pub read: extern "C" fn(*mut KtDriver, *mut u8, usize) -> KtStatus,
    pub write: extern "C" fn(*mut KtDriver, *const u8, usize) -> KtStatus,
    pub close: extern "C" fn(*mut KtDriver) -> KtStatus,
}

#[repr(transparent)]
pub struct SyncPtr(pub *const u8);
unsafe impl Sync for SyncPtr {}
unsafe impl Send for SyncPtr {}

pub type KtDriverEntry = extern "C" fn(*mut KtDriver) -> KtStatus;
