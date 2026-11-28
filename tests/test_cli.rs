use std::path::PathBuf;
use std::time::Duration;
use vocab_popup::cli::{CliError, Config, help_message, parse_args};
use vocab_popup::notifier::MockNotifier;
use vocab_popup::vocab::Word;
use vocab_popup::{MockSleeper, TerminalNotifier, VocabCycle, run_app, run_burst};

#[test]
fn test_cli_defaults() {
    let empty_args: Vec<String> = vec![];
    let config = parse_args(empty_args)
        .expect("Phải parse thành công")
        .unwrap();

    assert_eq!(config.file, PathBuf::from("vocab/tu_vung.txt"));
    assert_eq!(config.interval, 300);
    assert_eq!(config.burst, 1);
    assert_eq!(config.burst_gap, 3);
    assert!(!config.once);
    assert!(!config.dry_run);
}

#[test]
fn test_cli_help_flag() {
    assert_eq!(parse_args(vec!["-h"]).unwrap(), None);
    assert_eq!(parse_args(vec!["--help"]).unwrap(), None);
    let help = help_message();
    assert!(help.contains("--file"));
    assert!(help.contains("--interval"));
    assert!(help.contains("--burst"));
    assert!(help.contains("--burst-gap"));
    assert!(help.contains("--once"));
    assert!(help.contains("--dry-run"));
}

#[test]
fn test_cli_all_arguments_space_separated() {
    let args = vec![
        "--file",
        "my_vocab.tsv",
        "--interval",
        "60",
        "--burst",
        "5",
        "--burst-gap",
        "2",
        "--once",
        "--dry-run",
    ];
    let config = parse_args(args).expect("Hợp lệ").unwrap();

    assert_eq!(config.file, PathBuf::from("my_vocab.tsv"));
    assert_eq!(config.interval, 60);
    assert_eq!(config.burst, 5);
    assert_eq!(config.burst_gap, 2);
    assert!(config.once);
    assert!(config.dry_run);
}

#[test]
fn test_cli_all_arguments_equals_separated() {
    let args = vec![
        "--file=custom.txt",
        "--interval=45",
        "--burst=2",
        "--burst-gap=1",
    ];
    let config = parse_args(args).expect("Hợp lệ").unwrap();

    assert_eq!(config.file, PathBuf::from("custom.txt"));
    assert_eq!(config.interval, 45);
    assert_eq!(config.burst, 2);
    assert_eq!(config.burst_gap, 1);
}

#[test]
fn test_cli_error_missing_value() {
    let test_cases = vec![
        vec!["--file"],
        vec!["--interval"],
        vec!["--burst"],
        vec!["--burst-gap"],
    ];

    for args in test_cases {
        let res = parse_args(args);
        assert!(matches!(res, Err(CliError::MissingArgument(_))));
    }
}

#[test]
fn test_cli_error_invalid_value() {
    let res = parse_args(vec!["--interval", "-10"]);
    assert!(matches!(res, Err(CliError::InvalidArgument { .. })));

    let res = parse_args(vec!["--interval=abc"]);
    assert!(matches!(res, Err(CliError::InvalidArgument { .. })));

    let res = parse_args(vec!["--burst", "0"]);
    assert!(matches!(res, Err(CliError::InvalidArgument { .. })));

    let res = parse_args(vec!["--burst=notanumber"]);
    assert!(matches!(res, Err(CliError::InvalidArgument { .. })));

    let res = parse_args(vec!["--burst-gap", "foo"]);
    assert!(matches!(res, Err(CliError::InvalidArgument { .. })));
}

#[test]
fn test_cli_error_unknown_option() {
    let res = parse_args(vec!["--fast"]);
    assert_eq!(res, Err(CliError::UnknownOption("--fast".to_string())));
}

#[test]
fn test_run_burst_logic() {
    let words = vec![
        Word::new("w1", "m1", "p1"),
        Word::new("w2", "m2", "p2"),
        Word::new("w3", "m3", "p3"),
    ];
    let mut cycle = VocabCycle::new(words, 123);
    let mock_notifier = MockNotifier::new();
    let mock_sleeper = MockSleeper::new();

    let count = run_burst(
        &mut cycle,
        &mock_notifier,
        &mock_sleeper,
        3,
        Duration::from_secs(2),
    )
    .expect("run_burst must succeed");

    assert_eq!(count, 3);
    assert_eq!(mock_notifier.count(), 3);
    // Với 3 từ, sleeper được gọi 2 lần giữa các từ trong burst
    let sleeps = mock_sleeper.recorded_sleeps();
    assert_eq!(sleeps.len(), 2);
    assert_eq!(sleeps[0], Duration::from_secs(2));
    assert_eq!(sleeps[1], Duration::from_secs(2));
}

#[test]
fn test_run_app_once_mode() {
    let mock_notifier = MockNotifier::new();
    let mock_sleeper = MockSleeper::new();

    let config = Config {
        file: PathBuf::from("vocab/tu_vung.txt"),
        once: true,
        dry_run: false,
        interval: 100,
        burst: 2,
        burst_gap: 1,
    };

    let result = run_app(&config, &mock_notifier, &mock_sleeper, 9999);
    assert!(result.is_ok(), "Chạy ở chế độ --once phải hoàn thành Ok");
    assert_eq!(mock_notifier.count(), 2);

    let sleeps = mock_sleeper.recorded_sleeps();
    assert_eq!(sleeps.len(), 1); // 1 sleep giữa 2 từ trong burst
    assert_eq!(sleeps[0], Duration::from_secs(1));
}

#[test]
fn test_run_app_dry_run_with_terminal_notifier() {
    let notifier = TerminalNotifier;
    let mock_sleeper = MockSleeper::new();

    let config = Config {
        file: PathBuf::from("vocab/tu_vung.txt"),
        once: true,
        dry_run: true,
        interval: 10,
        burst: 1,
        burst_gap: 0,
    };

    let result = run_app(&config, &notifier, &mock_sleeper, 1234);
    assert!(result.is_ok());
}

#[test]
fn test_run_app_nonexistent_file_returns_error() {
    let mock_notifier = MockNotifier::new();
    let mock_sleeper = MockSleeper::new();

    let config = Config {
        file: PathBuf::from("nonexistent_vocab_file_12345.tsv"),
        once: true,
        dry_run: false,
        interval: 10,
        burst: 1,
        burst_gap: 0,
    };

    let result = run_app(&config, &mock_notifier, &mock_sleeper, 1234);
    assert!(
        result.is_err(),
        "File không tồn tại phải trả về Result::Err an toàn"
    );
}
