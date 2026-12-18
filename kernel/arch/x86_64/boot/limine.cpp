#include <limine.hpp>
#include <types.hpp>

namespace limine {
    extern "C"
    {
    __attribute__((used, section(".limine_requests"))) volatile u64 limine_base_revision[] =
        LIMINE_BASE_REVISION(6);

    __attribute__((used, section(".limine_requests"))) volatile limine_framebuffer_request framebuffer_request = {
        .id = LIMINE_FRAMEBUFFER_REQUEST_ID,
        .revision = 0,
    };

    __attribute__((used, section(".limine_requests"))) volatile limine_rsdp_request rsdp_request = {
        .id = LIMINE_RSDP_REQUEST_ID,
        .revision = 0,
    };

    __attribute__((used, section(".limine_requests"))) volatile limine_memmap_request memmap_request = {
        .id = LIMINE_MEMMAP_REQUEST_ID,
        .revision = 0,
    };

    __attribute__((used, section(".limine_requests"))) volatile limine_hhdm_request hhdm_request = {
        .id = LIMINE_HHDM_REQUEST_ID,
        .revision = 0,
    };

    __attribute__((used, section(".limine_requests"))) volatile limine_module_request module_request = {
        .id = LIMINE_MODULE_REQUEST_ID,
        .revision = 0,
    };

    __attribute__((used, section(".limine_requests"))) volatile limine_mp_request mp_request = {
        .id = LIMINE_MP_REQUEST_ID,
        .revision = 0,
    };

    __attribute__((used, section(".limine_requests"))) volatile limine_executable_address_request executable_address_request  = {
        .id = LIMINE_EXECUTABLE_ADDRESS_REQUEST_ID,
        .revision = 0,
    };

    __attribute__((used, section(".limine_requests_start"))) volatile u64 limine_requests_start_marker[] =
        LIMINE_REQUESTS_START_MARKER;

    __attribute__((used, section(".limine_requests_end"))) volatile u64 limine_requests_end_marker[] =
        LIMINE_REQUESTS_END_MARKER;
    }
}