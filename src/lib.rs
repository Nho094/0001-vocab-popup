pub mod cli;
pub mod notifier;
pub mod vocab;

use std::error::Error;
use std::thread::sleep;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub use crate::cli::Config;
pub use crate::notifier::{Notifier, RealNotifier, format_word_notification};
pub use crate::vocab::{VocabCycle, Word, XorShift64, load_tsv_file, parse_tsv, shuffle_words};

/// Trait đại diện cho bộ điều khiển độ trễ (ngủ), giúp dễ dàng mock khi kiểm thử
pub trait Sleeper {
    fn sleep(&self, duration: Duration);
}

/// Triển khai mặc định gọi `std::thread::sleep`
#[derive(Debug, Default, Clone, Copy)]
pub struct RealSleeper;

impl Sleeper for RealSleeper {
    fn sleep(&self, duration: Duration) {
        sleep(duration);
    }
}

/// MockSleeper ghi nhận các khoảng thời gian sleep thay vì dừng thread thật
#[derive(Debug, Default, Clone)]
pub struct MockSleeper {
    pub sleeps: std::sync::Arc<std::sync::Mutex<Vec<Duration>>>,
}

impl MockSleeper {
    pub fn new() -> Self {
        Self {
            sleeps: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }

    pub fn recorded_sleeps(&self) -> Vec<Duration> {
        self.sleeps.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

impl Sleeper for MockSleeper {
    fn sleep(&self, duration: Duration) {
        if let Ok(mut list) = self.sleeps.lock() {
            list.push(duration);
        }
    }
}

/// TerminalNotifier phục vụ chế độ --dry-run: in trực tiếp ra stdout thay vì gọi thông báo hệ thống
#[derive(Debug, Default, Clone, Copy)]
pub struct TerminalNotifier;

impl Notifier for TerminalNotifier {
    fn notify(&self, title: &str, body: &str) -> Result<(), notifier::NotificationError> {
        println!("----------------------------------------");
        println!("[DRY-RUN] Từ vựng: {}", title);
        println!("----------------------------------------");
        println!("{}", body);
        println!("----------------------------------------");
        Ok(())
    }
}

/// Sinh seed ngẫu nhiên dựa trên thời gian thực tế hiện tại
pub fn generate_random_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x853c49e6748fea9b)
}

/// Thực hiện phát một đợt burst từ vựng (gồm `burst` từ, cách nhau `burst_gap` giây).
/// Trả về số lượng từ thực tế đã phát.
pub fn run_burst<N: Notifier, S: Sleeper>(
    cycle: &mut VocabCycle,
    notifier: &N,
    sleeper: &S,
    burst_count: usize,
    burst_gap: Duration,
) -> Result<usize, Box<dyn Error>> {
    let mut sent = 0;
    for i in 0..burst_count {
        if let Some(word) = cycle.next_word() {
            if let Err(e) = notifier.notify_word(&word) {
                eprintln!("[LỖI] Gửi thông báo thất bại: {e}");
            }
            sent += 1;

            // Nếu còn từ tiếp theo trong cùng đợt burst thì chờ burst_gap
            if i + 1 < burst_count && !burst_gap.is_zero() {
                sleeper.sleep(burst_gap);
            }
        } else {
            // Danh sách từ vựng rỗng
            break;
        }
    }
    Ok(sent)
}

/// Chạy ứng dụng với cấu hình và các thành phần phụ thuộc (dependency injection)
/// Trả về Ok(()) khi hoàn thành hoặc nhận tín hiệu dừng.
pub fn run_app<N: Notifier, S: Sleeper>(
    config: &Config,
    notifier: &N,
    sleeper: &S,
    seed: u64,
) -> Result<(), Box<dyn Error>> {
    // 1. Tải danh sách từ vựng
    let (words, warnings) = load_tsv_file(&config.file).map_err(|e| {
        format!(
            "Không thể đọc file từ vựng '{}': {}",
            config.file.display(),
            e
        )
    })?;

    for warn in warnings {
        eprintln!("[CẢNH BÁO] {warn}");
    }

    if words.is_empty() {
        return Err(format!(
            "File từ vựng '{}' không chứa từ nào hợp lệ.",
            config.file.display()
        )
        .into());
    }

    let mut cycle = VocabCycle::new(words, seed);
    let burst_gap = Duration::from_secs(config.burst_gap);
    let interval = Duration::from_secs(config.interval);

    // 2. Chế độ --once: phát 1 đợt burst rồi thoát ngay
    if config.once {
        run_burst(&mut cycle, notifier, sleeper, config.burst, burst_gap)?;
        return Ok(());
    }

    // 3. Vòng lặp phát từ vựng định kỳ
    loop {
        run_burst(&mut cycle, notifier, sleeper, config.burst, burst_gap)?;
        sleeper.sleep(interval);
    }
}
