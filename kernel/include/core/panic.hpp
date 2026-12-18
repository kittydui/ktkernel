#pragma once
#include "types.hpp"
#include <source_location>

namespace kernel {
    enum class panic_reason : u32 {
        unknown,
        assertion_failed,
        page_fault,
        general_protection_fault,
        invalid_opcode,
        double_fault,
        stack_overflow,
        out_of_memory,
        internal_error
    };

    struct panic_info_t {
        panic_reason reason;

        const char* message;
        std::source_location location;

        u64 faulting_address;
        u64 instruction_pointer;
        u64 stack_pointer;
        u64 error_code;
    };

    [[noreturn]] void panic_handler(const panic_info_t* panic_info);
    [[noreturn]] void panic(
        const char* message,
        const char* file,
        u64 line
    );
}
