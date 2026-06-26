use std::time::{Duration, Instant};

pub struct Timer {
    pub total: Duration,
    // When the timer is running, this is the Instant::now() at start (adjusted
    // for any time spent paused). When paused, it's None.
    running_since: Option<Instant>,
    // Accumulated elapsed time from all completed running intervals.
    elapsed_accumulated: Duration,
    pub finished_fired: bool,
}

impl Timer {
    pub fn new(total: Duration) -> Self {
        Self {
            total,
            running_since: Some(Instant::now()),
            elapsed_accumulated: Duration::ZERO,
            finished_fired: false,
        }
    }

    /// Total elapsed time (running + paused periods combined).
    fn elapsed(&self) -> Duration {
        let live = self
            .running_since
            .map(|s| s.elapsed())
            .unwrap_or(Duration::ZERO);
        self.elapsed_accumulated + live
    }

    /// Time left on the clock. Saturates at zero — never goes negative.
    pub fn remaining(&self) -> Duration {
        self.total.saturating_sub(self.elapsed())
    }

    pub fn is_finished(&self) -> bool {
        self.remaining() == Duration::ZERO
    }

    pub fn is_paused(&self) -> bool {
        self.running_since.is_none()
    }

    pub fn toggle_pause(&mut self) {
        if let Some(started) = self.running_since.take() {
            // Pausing: snapshot the elapsed time so we can resume from here.
            self.elapsed_accumulated += started.elapsed();
        } else {
            // Resuming: set the anchor to now.
            self.running_since = Some(Instant::now());
        }
    }

    pub fn reset(&mut self) {
        self.elapsed_accumulated = Duration::ZERO;
        self.running_since = Some(Instant::now());
        self.finished_fired = false;
    }

    /// Add seconds to the remaining time (i.e. extend the total).
    pub fn add_secs(&mut self, secs: u64) {
        self.total += Duration::from_secs(secs);
    }

    /// Subtract seconds from the remaining time. Won't go below current elapsed.
    pub fn sub_secs(&mut self, secs: u64) {
        let delta = Duration::from_secs(secs);
        let elapsed = self.elapsed();
        // Ensure total stays at least as large as what has already elapsed so
        // remaining() can't underflow past zero.
        if self.total.saturating_sub(delta) > elapsed {
            self.total -= delta;
        } else {
            self.total = elapsed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_running() {
        let t = Timer::new(Duration::from_secs(60));
        assert!(!t.is_paused());
        assert!(!t.is_finished());
    }

    #[test]
    fn remaining_does_not_exceed_total() {
        let t = Timer::new(Duration::from_secs(10));
        assert!(t.remaining() <= Duration::from_secs(10));
    }

    #[test]
    fn toggle_pause_stops_and_resumes() {
        let mut t = Timer::new(Duration::from_secs(60));
        t.toggle_pause();
        assert!(t.is_paused());
        let rem1 = t.remaining();
        std::thread::sleep(Duration::from_millis(50));
        let rem2 = t.remaining();
        // While paused, remaining must not change.
        assert_eq!(rem1, rem2);
        t.toggle_pause();
        assert!(!t.is_paused());
    }

    #[test]
    fn reset_restores_full_time() {
        let mut t = Timer::new(Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(100));
        t.reset();
        // After reset, remaining should be very close to the full total.
        assert!(t.remaining() > Duration::from_millis(4800));
    }

    #[test]
    fn add_secs_extends_time() {
        let mut t = Timer::new(Duration::from_secs(30));
        t.add_secs(15);
        assert_eq!(t.total, Duration::from_secs(45));
    }

    #[test]
    fn sub_secs_reduces_time() {
        let mut t = Timer::new(Duration::from_secs(30));
        t.sub_secs(10);
        assert_eq!(t.total, Duration::from_secs(20));
    }

    #[test]
    fn sub_secs_saturates_at_elapsed() {
        let mut t = Timer::new(Duration::from_secs(5));
        // Subtracting more than remaining should not panic or go negative.
        t.sub_secs(1000);
        assert_eq!(t.remaining(), Duration::ZERO);
    }

    #[test]
    fn zero_duration_is_immediately_finished() {
        let t = Timer::new(Duration::ZERO);
        assert!(t.is_finished());
    }
}
