#[repr(u32)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum KtStatus {
    Failed = 0xB0000000,
    Success = 0xB0000001,
}
