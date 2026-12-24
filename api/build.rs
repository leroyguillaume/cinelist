fn main() {
    // `sqlx::migrate!` reads the directory itself, so Cargo does not see a new
    // migration: without this the crate keeps the stale set.
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=migrations");
}
