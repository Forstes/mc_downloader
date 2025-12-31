use std::sync::atomic::{AtomicUsize, Ordering};

static DONE: AtomicUsize = AtomicUsize::new(0);

pub fn stage(name: &str) {
    eprintln!("\n==> {name}");
}

pub fn downloading(path: &str) {
    eprintln!("[..] {path}");
}

pub fn retry(path: &str, attempt: usize) {
    eprintln!("[!!] retry {attempt}: {path}");
}

pub fn done(path: &str) {
    let n = DONE.fetch_add(1, Ordering::Relaxed) + 1;
    eprintln!("[OK] ({n}) {path}");
}
