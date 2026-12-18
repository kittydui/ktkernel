#pragma once
#include "../std/buffer.hpp"

namespace kernel {
    class tar_archive {
    public:
        struct header {
            u8 m_name[100];
            u8 m_mode[8];
            u8 m_uid[8];
            u8 m_gid[8];
            u8 m_size[12];
            u8 m_mtime[12];
            u8 m_checksum[8];
            u8 m_typeflag;
            u8 m_linkname[100];
            u8 m_magic[6];
            u8 m_version[2];
            u8 m_uname[32];
            u8 m_gname[32];
            u8 m_devmajor[8];
            u8 m_devminor[8];
            u8 m_prefix[155];
            u8 m_padding[12];
        };
    public:
        explicit tar_archive(const char* filename);

        static tar_archive open(const char* filename) {
            return tar_archive(filename);
        }

        buffer<u8> read(const char* file) {
            usize offset = 0;
            while (offset + 512 <= archive_size) {
                auto* header = reinterpret_cast<const tar_header*>(archive_data + offset);
                if (header->name[0] == '\0')
                    break;

                usize file_size = parse_octal(header->size, 12);
                const u8* data = archive_data + offset + 512;
                if (name_matches(header, file_name))
                    return { data, file_size };

                offset += 512 + align_up(file_size, 512);
            }

            return {};
        }

    private:
        static usize parse_octal(const char* str, usize len)
        {
            usize result = 0;
            for (usize i = 0; i < len && str[i] >= '0' && str[i] <= '7'; i++)
                result = (result * 8) + (str[i] - '0');
            return result;
        }

        static usize align_up(usize value, usize alignment)
        {
            return (value + alignment - 1) & ~(alignment - 1);
        }

        static bool name_matches(const header* hdr, const char* name)
        {
            const char* entry_name = hdr->m_name;
            if (entry_name[0] == '.' && entry_name[1] == '/')
                entry_name += 2;
            if (name[0] == '.' && name[1] == '/')
                name += 2;
            const char* a = entry_name;
            const char* b = name;
            return strcmp(a, b) == 0;
        }

        buffer<u8> m_tar;
    };

    static_assert(sizeof(tar_archive::header) == 512);
}
