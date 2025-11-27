#[cfg(target_os = "hermit")]
#[path = "pal_hermit.rs"]
mod pal;

mod std_mutex;

pub struct Futex(std_mutex::Mutex);

impl lock_api::RawMutex for Futex {
    const INIT: Futex(std_mutex::Mutex::new());

    type GuardMarker;

    fn lock(&self) {
        todo!()
    }

    fn try_lock(&self) -> bool {
        todo!()
    }

    unsafe fn unlock(&self) {
        todo!()
    }
}
