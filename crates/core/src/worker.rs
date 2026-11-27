//! Background thread that ticks a `Job` on an interval.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub trait Job {
    type Config: Send + 'static;

    /// Delay before the next tick.
    fn interval(&self) -> Duration;
    fn tick(&mut self);
    fn reconfigure(&mut self, config: Self::Config);
    /// Runs on the worker thread before it exits.
    fn finish(&mut self) {}
}

enum Msg<C> {
    Reconfigure(C),
    Shutdown,
}

pub struct WorkerHandle<C> {
    name: String,
    tx: Sender<Msg<C>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl<C: Send + 'static> WorkerHandle<C> {
    /// `make` runs on the new thread, so the job needn't be `Send`.
    pub fn spawn<J, F>(name: &str, make: F) -> std::io::Result<Self>
    where
        J: Job<Config = C>,
        F: FnOnce() -> J + Send + 'static,
    {
        let (tx, rx) = mpsc::channel();
        let thread_name = name.to_owned();
        let thread = thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || run(&thread_name, make(), &rx))?;
        Ok(Self {
            name: name.to_owned(),
            tx,
            thread: Mutex::new(Some(thread)),
        })
    }

    pub fn reconfigure(&self, config: C) {
        if self.tx.send(Msg::Reconfigure(config)).is_err() {
            log::error!("{} thread is gone; config not applied", self.name);
        }
    }

    /// Waits for the thread. Idempotent.
    pub fn shutdown(&self) {
        let _ = self.tx.send(Msg::Shutdown);
        let thread = self.thread.lock().ok().and_then(|mut t| t.take());
        if let Some(thread) = thread
            && thread.join().is_err()
        {
            log::error!("{} thread panicked", self.name);
        }
    }
}

fn run<J: Job>(name: &str, mut job: J, rx: &Receiver<Msg<J::Config>>) {
    loop {
        // one bad tick shouldn't stop the worker for the rest of the run
        if catch_unwind(AssertUnwindSafe(|| job.tick())).is_err() {
            log::error!("{name} tick panicked; continuing");
        }
        match rx.recv_timeout(job.interval()) {
            Ok(Msg::Reconfigure(config)) => job.reconfigure(config),
            Ok(Msg::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
    job.finish();
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Counter {
        ticks: Sender<u32>,
        n: u32,
        finished: Sender<u32>,
    }

    impl Job for Counter {
        type Config = u32;

        fn interval(&self) -> Duration {
            Duration::from_secs(60)
        }

        fn tick(&mut self) {
            self.n += 1;
            assert!(self.n != 2, "second tick panics");
            let _ = self.ticks.send(self.n);
        }

        fn reconfigure(&mut self, config: u32) {
            self.n = config;
        }

        fn finish(&mut self) {
            let _ = self.finished.send(self.n);
        }
    }

    #[test]
    fn ticks_reconfigures_survives_panic_and_finishes() {
        let (ticks, tick_rx) = mpsc::channel();
        let (finished, finish_rx) = mpsc::channel();
        let handle = WorkerHandle::spawn("test", move || Counter {
            ticks,
            n: 0,
            finished,
        })
        .unwrap();
        let wait = || tick_rx.recv_timeout(Duration::from_secs(5)).unwrap();

        assert_eq!(wait(), 1);
        handle.reconfigure(1); // next tick is 2, which panics
        handle.reconfigure(9);
        assert_eq!(wait(), 10, "worker survived the panic");

        handle.shutdown();
        handle.shutdown();
        assert_eq!(finish_rx.recv_timeout(Duration::from_secs(5)).unwrap(), 10);
    }
}
