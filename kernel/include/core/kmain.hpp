#pragma once
#include <bootinfo.hpp>

namespace kernel {
    void kmain(const boot_info_t& boot_info);
}