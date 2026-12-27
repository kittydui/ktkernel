#!/usr/bin/env nu

const iso_path = "kernel.iso"
const ovmf_path = "misc/OVMF.fd"

def main [
    --debug
    --iso: string = $iso_path
    --memory: string = "2G"
    --cpu: string = "qemu64"
] {
    if not ($iso | path exists) {
        error make {
            msg: $"ISO not found: ($iso). Build it first."
        }
    }

    mut args = [
        "-machine" "q35"
        "-cpu" $cpu
        "-m" $memory
        "-bios" $ovmf_path
        "-cdrom" $iso
        "-boot" "d"
        "-chardev" "stdio,id=serial0,signal=off"
        "-serial" "chardev:serial0"
        "-monitor" "none"
        "-no-reboot"
        "-no-shutdown"
    ]

    if $debug {
        print "Starting QEMU in debugging mode..."
        print "GDB server: localhost:1234"
        print "Waiting for debugger connection..."

        $args = ($args | append [
            "-S"
            "-gdb" "tcp::1234"
        ])
    }

    ^qemu-system-x86_64 ...$args
}
