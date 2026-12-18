#!/usr/bin/env nu

let qemu_args = [
    "-m" "4096"
    "-machine" "q35"
    "-bios" "./config/OVMF.fd"
    "-cdrom" "./build/kernel.iso"
    "-boot" "d"
    "-no-reboot"
    "-no-shutdown"
    "-serial" "stdio"
    "-d" "int"
    "-D" "qemu.log"
    "-device" "isa-debug-exit,iobase=0xf4,iosize=0x04"
]

# Enable GDB debugging with -s -S.
let debug = false

let args = if $debug {
    $qemu_args ++ ["-s" "-S"]
} else {
    $qemu_args
}

^qemu-system-x86_64 ...$args