set(KERNEL_SOURCES
    ${CMAKE_CURRENT_LIST_DIR}/core/kmain.cpp
    ${CMAKE_CURRENT_LIST_DIR}/core/panic.cpp
    ${CMAKE_CURRENT_LIST_DIR}/utilities/cxxabi.cpp
    ${CMAKE_CURRENT_LIST_DIR}/utilities/string.cpp
)

set(KERNEL_HEADERS
    ${CMAKE_CURRENT_LIST_DIR}/include/arch/boot.hpp

    ${CMAKE_CURRENT_LIST_DIR}/include/core/kmain.hpp
    ${CMAKE_CURRENT_LIST_DIR}/include/core/panic.hpp

    ${CMAKE_CURRENT_LIST_DIR}/include/mm/allocator.hpp
    ${CMAKE_CURRENT_LIST_DIR}/include/mm/heap.hpp
    ${CMAKE_CURRENT_LIST_DIR}/include/mm/mm.hpp

    ${CMAKE_CURRENT_LIST_DIR}/include/std/buffer.hpp

    ${CMAKE_CURRENT_LIST_DIR}/include/std/c/string.hpp

    ${CMAKE_CURRENT_LIST_DIR}/include/utilities/tar.hpp
)

set(KERNEL_INCLUDE_DIRECTORY
    ${CMAKE_CURRENT_LIST_DIR}/include
)