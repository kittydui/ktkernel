#include <bootinfo.hpp>

#include "requests.hpp"
#include "core/kmain.hpp"

namespace kernel::arch {
    extern "C" void boot() {
        boot_info_t boot_info{};
        auto* kernel_address = limine::executable_address_request.response;
        if (kernel_address == nullptr) {
            return;
        }
        boot_info.m_kernel_physical_base = kernel_address->physical_base;
        boot_info.m_kernel_virtual_base = kernel_address->virtual_base;

        if (limine::hhdm_request.response == nullptr) {
            return;
        }
        boot_info.m_hhdm_offset = limine::hhdm_request.response->offset;

        if (limine::framebuffer_request.response == nullptr ||
            !limine::framebuffer_request.response->framebuffer_count) {
            return;
        }
        boot_info.m_framebuffer = limine::framebuffer_request.response->framebuffers[0];

        if (limine::module_request.response == nullptr ||
            !limine::module_request.response->module_count) {
            return;
        }
        boot_info.m_kernel_tar = limine::module_request.response->modules[0];

        kmain(boot_info);
    }
}
