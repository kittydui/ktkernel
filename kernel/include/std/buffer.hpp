#pragma once
#include <types.hpp>

namespace kernel {
    template <typename T>
    class buffer {
    public:
        const T* m_data = nullptr;
        usize m_size = 0;

        explicit operator bool() const { return m_data != nullptr; }
    };
}
