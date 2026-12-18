#pragma once

#include <limine.hpp>
#include <types.hpp>

namespace limine {
    extern "C"
    {
        extern volatile u64 limine_base_revision[];

        extern volatile limine_framebuffer_request framebuffer_request;
        extern volatile limine_rsdp_request rsdp_request;
        extern volatile limine_memmap_request memmap_request;
        extern volatile limine_hhdm_request hhdm_request;
        extern volatile limine_executable_address_request executable_address_request;
        extern volatile limine_module_request module_request;
        extern volatile limine_mp_request mp_request;

        extern volatile u64 limine_requests_start_marker[];
        extern volatile u64 limine_requests_end_marker[];
    }
}