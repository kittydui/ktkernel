#include "mm/paging.hpp"
#include "intrinsics.hpp"

namespace kernel::arch::paging {
[[nodiscard]] u64 get_root_page_table() {
    return read_cr3() & static_cast<u64>(page_flags::address_mask);
}
[[nodiscard]] u64 get_address_space() {
    return read_cr3();
}
}
