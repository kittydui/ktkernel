#pragma once
#include <types.hpp>

namespace kernel {
    template <typename T>
    class vector {
    public:
        vector() = default;

        ~vector() {

        }

    private:
        T* m_data = nullptr;
        usize m_size = 0;
        usize m_cap = 0;
    };
}
