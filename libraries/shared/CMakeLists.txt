include(${CMAKE_CURRENT_LIST_DIR}/filelist.cmake)

add_library(shared INTERFACE)

target_sources(shared INTERFACE
    ${SHARED_HEADERS}
)

target_include_directories(shared INTERFACE
    ${SHARED_INCLUDE_DIRECTORY}
    ${LIBCXX_INCLUDE_DIR}
)