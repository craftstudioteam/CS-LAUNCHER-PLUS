use rayon::{ThreadPool, ThreadPoolBuilder};
use std::num::NonZeroUsize;

/// Keep launcher background work from creating an unbounded number of threads.
/// One logical CPU is left available where possible for the game/UI.
pub fn recommended_worker_count() -> usize {
    let logical = std::thread::available_parallelism()
        .unwrap_or(NonZeroUsize::new(2).expect("2 is non-zero"))
        .get();
    logical.saturating_sub(1).clamp(1, 4)
}

pub struct WorkScheduler {
    pool: ThreadPool,
}

impl WorkScheduler {
    pub fn new(worker_count: usize) -> Result<Self, rayon::ThreadPoolBuildError> {
        let workers = worker_count.clamp(1, 4);
        let pool = ThreadPoolBuilder::new()
            .num_threads(workers)
            .thread_name(|index| format!("blaze-worker-{index}"))
            .build()?;
        Ok(Self { pool })
    }

    pub fn recommended() -> Result<Self, rayon::ThreadPoolBuildError> {
        Self::new(recommended_worker_count())
    }

    /// Runs independent launcher tasks in the bounded pool.
    /// Do not submit frame-critical rendering or Minecraft game-thread work here.
    pub fn install<T: Send>(&self, task: impl FnOnce() -> T + Send) -> T {
        self.pool.install(task)
    }

    pub fn worker_count(&self) -> usize {
        self.pool.current_num_threads()
    }
}
