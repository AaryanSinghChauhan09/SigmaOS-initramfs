# SigmaOS-initramfs

Initramfs builder with two layers:

- `cpio` / `pack` — `newc` archive writer and directory-tree packer
  (mkinitcpio/archiso-style image generation).
- Hook pipeline — TOML hook definitions with `depends`/`order`,
  deterministic topological ordering, cycle/missing-dependency
  detection, and JSON build plans for `sigmaos-rebuild`.

The archive writer accepts normalized relative paths only. Packing reports
filesystem read errors directly, and entries larger than the `newc` format
can represent are rejected instead of being truncated.

## Usage

```sh
cargo run -- --config /etc/sigmaos/initramfs.toml --dry-run
cargo run -- --config initramfs.toml --json
cargo run -- --rootfs /path/to/rootfs --out /boot/initramfs.img
```

## Config format

```toml
image = "/boot/initramfs-6.1.img"
compression = "zstd"
kernel = "6.1.0"

[[hooks]]
name = "base"
order = 10
[hooks.payload]
binaries = ["busybox", "modprobe"]

[[hooks]]
name = "storage"
depends = ["base"]
order = 20
[hooks.payload]
modules = ["nvme", "xhci_hcd", "ext4"]
```

## Guarantees

- Deterministic hook ordering (topo sort + order/name tie-break)
- Cycle and missing-dependency detection with named errors
- `#![forbid(unsafe_code)]`; fail-fast errors; GPL-3.0-or-later

Part of the SigmaOS multi-repository component ecosystem.

## What's next

- Declared next milestone: Integration testing
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **Core System** repositories:

- [SigmaOS-sigma-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-sigma-kernel) — no_std operating system core — boot info parsing (Multiboot2/Limine), physical memory management, VFS with cpio initramfs, 16550 UART, VirtIO-MMIO queues, syscall ABI, and linear framebuffer output
- [SigmaOS-sigma-sh](https://github.com/AaryanSinghChauhan09/SigmaOS-sigma-sh) — Rescue shell with builtins (ls, ps, mem, reboot, launch) for boot debugging
- [SigmaOS-sigma-sys](https://github.com/AaryanSinghChauhan09/SigmaOS-sigma-sys) — a `no_std` userspace shim
- [SigmaOS-sigma-bootloader](https://github.com/AaryanSinghChauhan09/SigmaOS-sigma-bootloader) — Multiboot2 boot header and tag generation — produces the MB2 header embedded in the kernel image (magic, arch, header length, checksum, header tags for framebuffer, memory map, and module loading)
- [SigmaOS-live-installer](https://github.com/AaryanSinghChauhan09/SigmaOS-live-installer) — System installer and Debian-style declarative preseed planner
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — Bootable SigmaOS live images and installer pipeline for Arch and Debian trixie
