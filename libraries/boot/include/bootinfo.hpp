#pragma once
#include <types.hpp>

#include "limine.hpp"

namespace kernel {
    struct boot_info_t {
        u64 m_kernel_physical_base;
        u64 m_kernel_virtual_base;
        u64 m_kernel_size;
        u64 m_hhdm_offset;
        limine_file* m_kernel_tar;
        limine_framebuffer* m_framebuffer;
    };
} // namespace kernel