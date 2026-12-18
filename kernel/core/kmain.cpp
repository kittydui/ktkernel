#include <bootinfo.hpp>

namespace kernel {
    void kmain(const boot_info_t& boot_info) {

        while (true) {asm("hlt");}
    }
}