// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_initramfs::cpio::CpioEntry;

#[test]
fn cpio_entry_file_builds_regular_payload() {
    // Arrange
    let payload = b"#!/bin/sh\nexec /sbin/init\n";

    // Act
    let entry = CpioEntry::file("init", payload.to_vec());

    // Assert
    assert_eq!(entry.path, "init");
    assert_eq!(entry.data, payload);
}
