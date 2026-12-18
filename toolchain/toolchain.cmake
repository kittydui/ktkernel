set(CMAKE_SYSTEM_NAME Generic)
set(CMAKE_SYSTEM_PROCESSOR x86_64)

set(CMAKE_C_COMPILER_TARGET x86_64-unknown-none-elf)
set(CMAKE_CXX_COMPILER_TARGET x86_64-unknown-none-elf)
set(CMAKE_ASM_COMPILER_TARGET x86_64-unknown-none-elf)

set(CMAKE_C_FLAGS_INIT "")
string(JOIN " " CMAKE_C_FLAGS_INIT
    -ffreestanding
    -fno-stack-protector
    -fno-pic
    -mno-red-zone
    -mcmodel=kernel
)

set(CMAKE_CXX_FLAGS_INIT "")
string(JOIN " " CMAKE_CXX_FLAGS_INIT
    -ffreestanding
    -fno-stack-protector
    -fno-pic
    -fno-exceptions
    -fno-rtti
    -fno-threadsafe-statics
    -fno-use-cxa-atexit
    -mno-red-zone
    -mcmodel=kernel
)

set(CMAKE_ASM_FLAGS_INIT
    "--target=x86_64-unknown-none-elf"
)

set(CMAKE_EXE_LINKER_FLAGS_INIT
    "-fuse-ld=lld -nostdlib"
)

set(CMAKE_TRY_COMPILE_TARGET_TYPE STATIC_LIBRARY)
set(CMAKE_CXX_SCAN_FOR_MODULES OFF)