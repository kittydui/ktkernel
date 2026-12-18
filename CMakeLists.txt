cmake_minimum_required(VERSION 3.28)

include(toolchain/toolchain.cmake)

project(kernel LANGUAGES CXX ASM)

set(CMAKE_CXX_STANDARD 26)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

set(LIBCXX_INCLUDE_DIR
        "${PROJECT_SOURCE_DIR}/toolchain/libcxx/include/c++/v1"
)

set(KERNEL_ARCH "x86_64" CACHE STRING "Target kernel architecture")

set(KERNEL_ARCH_SUPPORTED
        x86_64
)

set_property(CACHE KERNEL_ARCH PROPERTY STRINGS ${KERNEL_ARCH_SUPPORTED})

if(NOT KERNEL_ARCH IN_LIST KERNEL_ARCH_SUPPORTED)
    message(FATAL_ERROR
            "Unsupported architecture: ${KERNEL_ARCH}\n"
            "Supported architectures: ${KERNEL_ARCH_SUPPORTED}"
    )
endif()

message(STATUS "Kernel architecture: ${KERNEL_ARCH}")

add_subdirectory(libraries/boot)
add_subdirectory(libraries/shared)

# Keep the kernel last.
add_subdirectory(kernel)

install(
        TARGETS kernel
        RUNTIME DESTINATION boot
)

install(
        FILES "${CMAKE_SOURCE_DIR}/config/config.toml"
        DESTINATION system
)