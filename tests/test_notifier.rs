use vocab_popup::notifier::{
    MockNotifier, NotificationError, Notifier, RealNotifier, format_word_notification,
};
use vocab_popup::vocab::Word;

#[test]
fn test_notification_formatting_all_fields() {
    let word = Word::new("あい", "love", "ai");
    let (title, body) = format_word_notification(&word);
    assert_eq!(title, "あい");
    assert_eq!(body, "love\n/[ai]/");
}

#[test]
fn test_notification_formatting_empty_fields() {
    let word_no_ipa = Word::new("apple", "quả táo", "");
    let (t1, b1) = format_word_notification(&word_no_ipa);
    assert_eq!(t1, "apple");
    assert_eq!(b1, "quả táo");

    let word_no_meaning = Word::new("banana", "", "bəˈnænə");
    let (t2, b2) = format_word_notification(&word_no_meaning);
    assert_eq!(t2, "banana");
    assert_eq!(b2, "/[bəˈnænə]/");

    let word_all_empty = Word::new("", "", "");
    let (t3, b3) = format_word_notification(&word_all_empty);
    assert_eq!(t3, "");
    assert_eq!(b3, "");
}

#[test]
fn test_mock_notifier_records_history() {
    let notifier = MockNotifier::new();

    let words = vec![
        Word::new("one", "một", "wʌn"),
        Word::new("two", "hai", "tuː"),
        Word::new("three", "ba", "θriː"),
    ];

    for w in &words {
        assert!(notifier.notify_word(w).is_ok());
    }

    assert_eq!(notifier.count(), 3);
    let history = notifier.sent_notifications();
    assert_eq!(history.len(), 3);
    assert_eq!(history[0], ("one".to_string(), "một\n/[wʌn]/".to_string()));
    assert_eq!(history[1], ("two".to_string(), "hai\n/[tuː]/".to_string()));
    assert_eq!(
        history[2],
        ("three".to_string(), "ba\n/[θriː]/".to_string())
    );

    notifier.clear();
    assert_eq!(notifier.count(), 0);
    assert!(notifier.sent_notifications().is_empty());
}

#[test]
fn test_mock_notifier_handles_error() {
    let notifier = MockNotifier::new();
    notifier.set_should_fail(true);

    let word = Word::new("test", "thử", "test");
    let res = notifier.notify_word(&word);
    assert!(res.is_err());
    assert_eq!(notifier.count(), 0);
}

#[test]
fn test_real_notifier_safe_execution_not_found() {
    // Gọi một lệnh không tồn tại trong hệ thống
    let notifier = RealNotifier::with_command("this_command_definitely_does_not_exist_xyz123");
    let res = notifier.notify("Title", "Body");

    assert!(
        res.is_err(),
        "Lệnh không tồn tại phải trả về Result::Err an toàn"
    );
    match res.unwrap_err() {
        NotificationError::ExecutionFailed(io_err) => {
            assert_eq!(io_err.kind(), std::io::ErrorKind::NotFound);
        }
        err => panic!(
            "Kỳ vọng ExecutionFailed(NotFound), nhưng nhận được {:?}",
            err
        ),
    }
}

#[test]
fn test_real_notifier_safe_execution_exit_code_failure() {
    let fail_notifier = RealNotifier::with_command("false");
    let res = fail_notifier.notify("Test", "Failing");

    assert!(
        res.is_err(),
        "Lệnh 'false' thất bại phải trả về Result::Err an toàn"
    );
    match res.unwrap_err() {
        NotificationError::CommandFailed { code, .. } => {
            assert_eq!(code, Some(1));
        }
        err => panic!("Kỳ vọng CommandFailed với code 1, nhận được {:?}", err),
    }
}

#[test]
fn test_real_notifier_successful_command_execution() {
    // Dùng 'true' làm command thành công để kiểm tra flow thành công của RealNotifier
    let notifier = RealNotifier::with_command("true")
        .with_expire_time(5000)
        .with_urgency("normal");

    let word = Word::new("success", "thành công", "səkˈsɛs");
    let res = notifier.notify_word(&word);
    assert!(
        res.is_ok(),
        "Lệnh 'true' phải thực thi thành công mà không có lỗi"
    );
}
