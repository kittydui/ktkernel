#pragma once
#include <types.hpp>

namespace kernel {
    void* kmalloc(usize sz);
    void kfree(void* ptr);
}
