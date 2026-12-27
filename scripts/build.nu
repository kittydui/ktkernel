const driver_target = "misc/driver_target.json"
const driver_install = "sysroot/system/drivers"
const kernel_install = "sysroot/boot/kernel"

# find all driver projects
def collect_drivers [] {
    glob "drivers/*/Cargo.toml"
        | each { |manifest| $manifest | path dirname }
}

# driver (cdylibs)
def build_drivers [profile: string] {
    let drivers = collect_drivers
    let cargo_profile = if $profile == "release" { ["--release"] } else { [] }
    let driver_output = $"drivers/target/driver_target/($profile)"

    for driver in $drivers {
        let manifest = $"($driver)/Cargo.toml"
        let package = (open $manifest | get package.name)

        print $"Building driver: ($package)"

        let result = (
            ^cargo build
                --manifest-path $manifest
                --target $driver_target
                --target-dir drivers/target
                ...$cargo_profile
                | complete
        )

        if $result.exit_code != 0 {
            print -e $result.stderr
            error make { msg: $"Failed to build ($package)" }
        }

        let library = ($package | str replace -a "-" "_")

        let artifacts = (
            glob $"($driver_output)/*"
                | where { |file|
                    let parsed = ($file | path parse)

                    [
                        ($parsed.stem == $"lib($library)")
                        ($parsed.extension in ["so", "dll", "dylib"])
                    ] | all { |condition| $condition }
                }
        )

        if ($artifacts | is-empty) {
            error make { msg: $"Missing cdylib for ($package)" }
        }

        for artifact in $artifacts {
            cp $artifact $driver_install
        }
    }
}

# bootloader executable
def build_bootloader [profile: string] {
    print $"Building custom bootloader: ($profile)"

    if $profile == "release" {
        ^cargo build --package bootloader --release
    } else {
        ^cargo build --package bootloader
    }
}

# kernel executable
def build_kernel [profile: string] {
    print $"Building kernel: ($profile)"

    if $profile == "release" {
        ^cargo build --package kernel --release
    } else {
        ^cargo build --package kernel
    }
}

# create shared sysroot directories
def create_dirs [] {
    mkdir sysroot
    mkdir sysroot/efi/boot
    mkdir sysroot/system
    mkdir sysroot/system/drivers
    mkdir sysroot/system/fonts
}

# Limine-specific setup
def limine_setup [] {
    mkdir sysroot/boot/limine

    ^tar -cvf sysroot/boot/system.tar -C sysroot/system .

    cp -v misc/limine.conf limine/limine-bios.sys limine/limine-bios-cd.bin limine/limine-uefi-cd.bin sysroot/boot/limine/
    cp -v limine/BOOTX64.EFI limine/BOOTIA32.EFI sysroot/efi/boot/
}

# package using Limine and xorriso
def package_limine [] {
    print "Packaging Limine ISO..."

    limine_setup

    let result = (
        ^xorriso
            -as mkisofs
            -R -r -J
            -b boot/limine/limine-bios-cd.bin
            -no-emul-boot
            -boot-load-size 4
            -boot-info-table
            -hfsplus
            -apm-block-size 2048
            --efi-boot boot/limine/limine-uefi-cd.bin
            -efi-boot-part
            --efi-boot-image
            --protective-msdos-label
            -o kernel.iso
            sysroot
            | complete
    )

    if $result.exit_code != 0 {
        print -e $result.stderr
        error make { msg: "Failed to create Limine ISO" }
    }

    let result = (
        ^limine/limine.exe bios-install kernel.iso
            | complete
    )

    if $result.exit_code != 0 {
        print -e $result.stderr
        error make { msg: "Limine BIOS installation failed" }
    }
}

# package using the custom bootloader
def package_custom_bootloader [] {
    print "Packaging custom bootloader..."

    ^tar -cvf sysroot/boot/system.tar -C sysroot/system .

    # TODO: Add custom bootloader-specific packaging.
}

def package_kernel [profile: string] {
    print $"Packaging kernel: ($profile)"

    let kernel_output = if $profile == "release" {
        "target/x86_64-unknown-none/release/kernel"
    } else {
        "target/x86_64-unknown-none/debug/kernel"
    }

    if not ($kernel_output | path exists) {
        error make {
            msg: $"Kernel binary not found: ($kernel_output)"
        }
    }

    cp $kernel_output $kernel_install
}

# full build
def build [
    --custom-bootloader
    --limine
    --debug
    --release
] {
    if $custom_bootloader == $limine {
        error make {
            msg: "Select exactly one: --custom-bootloader or --limine"
        }
    }

    if $debug and $release {
        error make {
            msg: "Cannot specify both --debug and --release"
        }
    }

    let profile = if $release { "release" } else { "debug" }

    print $"Building configuration: ($profile)"

    create_dirs

    build_drivers $profile
    build_kernel $profile
    package_kernel $profile

    if $custom_bootloader {
        build_bootloader $profile
        package_custom_bootloader
    } else {
        package_limine
    }
}

# entry point
def main [
    --custom-bootloader
    --limine
    --debug
    --release
] {
    if $custom_bootloader {
        build --custom-bootloader --debug=$debug --release=$release
    } else if $limine {
        build --limine --debug=$debug --release=$release
    } else {
        error make {
            msg: "Specify --custom-bootloader or --limine"
        }
    }
}
