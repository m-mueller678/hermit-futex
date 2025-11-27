mod pal;
mod std_mutex;

pub struct Futex(std_mutex::Mutex);

unsafe impl lock_api::RawMutex for Futex {
    const INIT: Self = Futex(std_mutex::Mutex::new());

    type GuardMarker = lock_api::GuardSend;

    fn lock(&self) {
        self.0.lock();
    }

    fn try_lock(&self) -> bool {
        self.0.try_lock()
    }

    unsafe fn unlock(&self) {
        unsafe { self.0.unlock() };
    }
}
