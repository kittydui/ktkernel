#pragma once
#include "types.hpp"

namespace kernel::arch::paging {
    enum class page_flags : usize {
       present = 1ULL << 0,
       writable = 1ULL << 1,
       user = 1ULL << 2,
       write_through = 1ULL << 3,
       cache_disable = 1ULL << 4,
       accessed = 1ULL << 5,
       dirty = 1ULL << 6,
       huge_page = 1ULL << 7,
       global = 1ULL << 8,
       nx = 1ULL << 63,
       address_mask = 0x000FFFFFFFFFF000ULL,
    };

    inline page_flags operator|(page_flags a, page_flags b)
    {
        return static_cast<page_flags>(static_cast<uint64_t>(a) | static_cast<uint64_t>(b));
    }

    inline uint64_t operator&(uint64_t a, page_flags b)
    {
        return a & static_cast<uint64_t>(b);
    }

    inline uint64_t operator|(uint64_t a, page_flags b)
    {
        return a | static_cast<uint64_t>(b);
    }

    [[nodiscard]] u64 get_root_page_table();
    [[nodiscard]] u64 get_address_space();
}
