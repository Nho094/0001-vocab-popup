use std::process::exit;
use vocab_popup::cli::{help_message, parse_from_env};
use vocab_popup::notifier::RealNotifier;
use vocab_popup::{RealSleeper, TerminalNotifier, generate_random_seed, run_app};

fn main() {
    let config = match parse_from_env() {
        Ok(Some(cfg)) => cfg,
        Ok(None) => {
            // Người dùng yêu cầu xem trợ giúp (--help)
            println!("{}", help_message());
            return;
        }
        Err(err) => {
            eprintln!("Lỗi cú pháp tham số: {err}\n");
            eprintln!("{}", help_message());
            exit(1);
        }
    };

    let seed = generate_random_seed();
    let sleeper = RealSleeper;

    let result = if config.dry_run {
        let notifier = TerminalNotifier;
        run_app(&config, &notifier, &sleeper, seed)
    } else {
        let notifier = RealNotifier::new();
        run_app(&config, &notifier, &sleeper, seed)
    };

    if let Err(e) = result {
        eprintln!("[LỖI] Ứng dụng dừng do sự cố: {e}");
        exit(1);
    }
}
