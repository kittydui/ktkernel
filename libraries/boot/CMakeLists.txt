include(${CMAKE_CURRENT_LIST_DIR}/filelist.cmake)

add_library(boot INTERFACE)

target_sources(boot INTERFACE
    ${BOOT_HEADERS}
)

target_include_directories(boot INTERFACE
    ${BOOT_INCLUDE_DIRECTORY}
)