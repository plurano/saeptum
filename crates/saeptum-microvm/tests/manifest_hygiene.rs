// SPDX-FileCopyrightText: 2026 Lusoris <lusoris@proton.me>
// SPDX-License-Identifier: EUPL-1.2

//! Executable checks on this crate's manifest.
//!
//! `saeptum-microvm` is a locked workspace member, takes `socket2` and `libc`
//! once from the workspace table, depends on `saeptum-capsule` by path, and
//! takes **no async runtime, no monitor binding, no build script and no
//! dependency on the operating system it moved from**. Each is asserted here.
//! `libc` serves the boot timer's one `unsafe` block alone; the crate's lint
//! tables are held by `tests/unsafe_exception.rs`.

use test_support::{Fallible, read};

/// The crate's own manifest.
const MANIFEST: &str = "crates/saeptum-microvm/Cargo.toml";

// --- Positive -------------------------------------------------------------

/// Positive: the crate is a named member with a lock entry.
#[test]
fn the_crate_is_a_locked_member() -> Fallible {
    assert!(read("Cargo.toml")?.contains("\"crates/saeptum-microvm\""));
    assert!(read("Cargo.lock")?.contains("name = \"saeptum-microvm\""));
    Ok(())
}

/// Positive: every dependency comes from the workspace or the sibling crate.
#[test]
fn the_dependencies_are_the_workspace_ones() -> Fallible {
    let manifest = read(MANIFEST)?;
    assert!(!manifest.is_empty(), "the crate manifest must exist");
    for expected in ["libc", "serde_json", "socket2", "thiserror"] {
        assert!(manifest.contains(&format!("{expected}.workspace = true")));
    }
    assert!(manifest.contains("saeptum-capsule = { path = \"../saeptum-capsule\" }"));
    Ok(())
}

// --- Negative -------------------------------------------------------------

/// Negative: no runtime, binding, build script or host-OS dependency.
#[test]
fn the_crate_declares_no_runtime_or_binding() -> Fallible {
    let manifest = read(MANIFEST)?;
    assert!(!manifest.is_empty(), "the crate manifest must exist");
    for refused in [
        "tokio",
        "async-std",
        "kvm-ioctls",
        "firecracker-",
        "libc = {",
        "bindgen",
        "\ncc",
        "aegis-",
    ] {
        assert!(
            !manifest.contains(refused),
            "{refused} is not a dependency of this crate"
        );
    }
    assert!(!manifest.contains("[build-dependencies]"));
    assert!(!manifest.contains("[[bin]]"));
    assert!(manifest.contains("publish = false"));
    Ok(())
}

// --- Boundary -------------------------------------------------------------

/// Boundary: `socket2` is pinned once, at the workspace root, and locked.
#[test]
fn socket2_is_pinned_once_and_locked() -> Fallible {
    let root = read("Cargo.toml")?;
    let pins = root
        .lines()
        .filter(|line| line.starts_with("socket2 = "))
        .count();
    assert_eq!(pins, 1, "socket2 is pinned exactly once");
    assert!(root.contains("socket2 = { version = \"0.6.5\""));
    assert!(read("Cargo.lock")?.contains("name = \"socket2\""));
    assert!(!read(MANIFEST)?.contains("socket2 = {"));
    Ok(())
}

/// Boundary: `libc` is pinned once, at the workspace root, and the lock holds
/// one `libc` for the whole workspace, `socket2` included.
#[test]
fn libc_is_pinned_once_and_locked() -> Fallible {
    let root = read("Cargo.toml")?;
    let lock = read("Cargo.lock")?;
    let pinned = versions_after(&root, "\nlibc = { version = \"");
    let locked = versions_after(&lock, "\nname = \"libc\"\nversion = \"");
    assert_eq!(root.matches("\nlibc = ").count(), 1, "one libc pin");
    assert_eq!(lock.matches("\nname = \"libc\"\n").count(), 1, "one lock");
    let ([Some(pin)], [Some(held)]) = (pinned.as_slice(), locked.as_slice()) else {
        return Err(format!("libc needs three plain numbers: {pinned:?} {locked:?}").into());
    };
    assert!(
        libc_lock_fits(*pin, *held),
        "lock {held:?} under pin {pin:?}"
    );
    Ok(())
}

/// Negative: a wildcard, a range, a short version and an operator are no pin.
#[test]
fn a_loose_version_is_no_pin() {
    for loose in [
        "0.2.*",
        "0.2.191, <0.3",
        "0.2",
        "*",
        ">=0.2.191",
        "=0.2.191",
        "",
    ] {
        assert_eq!(three_numbers(loose), None, "{loose} is not a plain version");
    }
    assert_eq!(three_numbers("0.2.191"), Some([0, 2, 191]));
}

/// Boundary: the lock may move ahead of the pin inside 0.2, never behind it.
#[test]
fn the_libc_lock_never_falls_behind_the_pin() {
    assert!(libc_lock_fits([0, 2, 191], [0, 2, 191]));
    assert!(libc_lock_fits([0, 2, 191], [0, 2, 192]));
    assert!(!libc_lock_fits([0, 2, 191], [0, 2, 100]));
    assert!(!libc_lock_fits([0, 2, 191], [0, 3, 0]));
    assert!(!libc_lock_fits([1, 0, 0], [1, 0, 0]));
}

/// Every quoted version that follows `marker`, `None` where it is not plain.
fn versions_after(text: &str, marker: &str) -> Vec<Option<[u32; 3]>> {
    text.split(marker)
        .skip(1)
        .map(|rest| rest.split('"').next().and_then(three_numbers))
        .collect()
}

/// `major.minor.patch` as numbers; anything else is `None`.
fn three_numbers(version: &str) -> Option<[u32; 3]> {
    let parts: Option<Vec<u32>> = version.split('.').map(|part| part.parse().ok()).collect();
    parts?.try_into().ok()
}

/// Whether the locked `libc` is in the 0.2 series and not older than the pin.
fn libc_lock_fits(pin: [u32; 3], held: [u32; 3]) -> bool {
    pin[..2] == [0, 2] && held[..2] == [0, 2] && held[2] >= pin[2]
}
