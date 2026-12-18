set(KERNEL_ARCH_SOURCES
    ${CMAKE_CURRENT_LIST_DIR}/boot/boot.cpp
    ${CMAKE_CURRENT_LIST_DIR}/boot/limine.cpp
    ${CMAKE_CURRENT_LIST_DIR}/mm/paging.cpp
    ${CMAKE_CURRENT_LIST_DIR}/mm/tlb.cpp
    ${CMAKE_CURRENT_LIST_DIR}/intrinsics.S
)

set(KERNEL_ARCH_HEADERS
    ${CMAKE_CURRENT_LIST_DIR}/include/mm/paging.hpp
)

set(KERNEL_ARCH_INCLUDE_DIRECTORY
    ${CMAKE_CURRENT_LIST_DIR}/
    ${CMAKE_CURRENT_LIST_DIR}/include
)