include(${CMAKE_CURRENT_LIST_DIR}/filelist.cmake)

set(KERNEL_ARCH_SOURCES)
set(KERNEL_ARCH_HEADERS)
set(KERNEL_ARCH_INCLUDE_DIRECTORY)

include(${CMAKE_CURRENT_LIST_DIR}/arch/${KERNEL_ARCH}/filelist.cmake)

add_executable(kernel)

target_sources(kernel PRIVATE
    ${KERNEL_SOURCES}
    ${KERNEL_HEADERS}
    ${KERNEL_ARCH_SOURCES}
    ${KERNEL_ARCH_HEADERS}
)

target_include_directories(kernel PRIVATE
    ${KERNEL_INCLUDE_DIRECTORY}
    ${KERNEL_ARCH_INCLUDE_DIRECTORY}
    ${LIBCXX_INCLUDE_DIR}
)

target_link_libraries(kernel PRIVATE
    shared
    boot
)

target_compile_options(kernel PRIVATE
    $<$<COMPILE_LANGUAGE:CXX>:-Wall>
    $<$<COMPILE_LANGUAGE:CXX>:-Wextra>
    $<$<COMPILE_LANGUAGE:CXX>:-Wpedantic>
)

target_link_options(kernel PRIVATE
    -fuse-ld=lld
    -nostdlib
    -nostdinc++
    -Wl,--build-id=none
    -Wl,-T,${PROJECT_SOURCE_DIR}/config/link.ld
)