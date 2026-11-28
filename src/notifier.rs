use crate::vocab::Word;
use std::fmt;
use std::process::Command;

/// Đại diện cho lỗi khi thực thi gửi thông báo
#[derive(Debug)]
pub enum NotificationError {
    /// Lỗi khi gọi command process (ví dụ không tìm thấy lệnh notify-send)
    ExecutionFailed(std::io::Error),
    /// Lệnh thực thi trả về mã lỗi không thành công (non-zero exit status)
    CommandFailed { code: Option<i32>, stderr: String },
}

impl fmt::Display for NotificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExecutionFailed(e) => write!(f, "Failed to execute notification command: {}", e),
            Self::CommandFailed { code, stderr } => {
                write!(
                    f,
                    "Notification command failed with exit code {:?}: {}",
                    code, stderr
                )
            }
        }
    }
}

impl std::error::Error for NotificationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ExecutionFailed(e) => Some(e),
            Self::CommandFailed { .. } => None,
        }
    }
}

/// Trait trừu tượng cho việc gửi thông báo
pub trait Notifier {
    /// Gửi thông báo từ đối tượng `Word`.
    /// Tiêu đề mặc định chứa từ vựng, nội dung chứa nghĩa và phiên âm (IPA).
    fn notify_word(&self, word: &Word) -> Result<(), NotificationError> {
        let (title, body) = format_word_notification(word);
        self.notify(&title, &body)
    }

    /// Gửi thông báo trực tiếp với tiêu đề và nội dung chỉ định
    fn notify(&self, title: &str, body: &str) -> Result<(), NotificationError>;
}

/// Định dạng tiêu đề và nội dung từ vựng hiển thị qua thông báo
pub fn format_word_notification(word: &Word) -> (String, String) {
    let title = word.word.clone();
    let body = if word.ipa.is_empty() {
        word.meaning.clone()
    } else if word.meaning.is_empty() {
        format!("/[{}]/", word.ipa)
    } else {
        format!("{}\n/[{}]/", word.meaning, word.ipa)
    };
    (title, body)
}

/// RealNotifier thực hiện gọi lệnh `notify-send` trên hệ điều hành.
/// Xử lý an toàn các lỗi (không tìm thấy binary, exit status lỗi) mà không panic.
#[derive(Debug, Clone, Default)]
pub struct RealNotifier {
    /// Cho phép tùy biến binary (mặc định "notify-send")
    command: String,
    /// Thời gian hiển thị thông báo tính bằng mili-giây (tùy chọn)
    expire_time_ms: Option<u32>,
    /// Mức độ khẩn cấp: "low", "normal", "critical" (tùy chọn)
    urgency: Option<String>,
}

impl RealNotifier {
    pub fn new() -> Self {
        Self {
            command: "notify-send".to_string(),
            expire_time_ms: None,
            urgency: None,
        }
    }

    pub fn with_command(command: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            expire_time_ms: None,
            urgency: None,
        }
    }

    pub fn with_expire_time(mut self, ms: u32) -> Self {
        self.expire_time_ms = Some(ms);
        self
    }

    pub fn with_urgency(mut self, urgency: impl Into<String>) -> Self {
        self.urgency = Some(urgency.into());
        self
    }
}

impl Notifier for RealNotifier {
    fn notify(&self, title: &str, body: &str) -> Result<(), NotificationError> {
        let mut cmd = Command::new(&self.command);

        if let Some(ms) = self.expire_time_ms {
            cmd.arg("-t").arg(ms.to_string());
        }

        if let Some(ref urgency) = self.urgency {
            cmd.arg("-u").arg(urgency);
        }

        cmd.arg(title).arg(body);

        let output = match cmd.output() {
            Ok(out) => out,
            Err(e) => return Err(NotificationError::ExecutionFailed(e)),
        };

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(NotificationError::CommandFailed {
                code: output.status.code(),
                stderr,
            });
        }

        Ok(())
    }
}

/// MockNotifier phục vụ kiểm thử đơn vị, lưu lại lịch sử các thông báo và có thể giả lập lỗi.
#[derive(Debug, Default, Clone)]
pub struct MockNotifier {
    /// Lịch sử các cặp (title, body) đã nhận
    pub notifications: std::sync::Arc<std::sync::Mutex<Vec<(String, String)>>>,
    /// Cấu hình giả lập trả về lỗi
    should_fail: std::sync::Arc<std::sync::Mutex<bool>>,
}

impl MockNotifier {
    pub fn new() -> Self {
        Self {
            notifications: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
            should_fail: std::sync::Arc::new(std::sync::Mutex::new(false)),
        }
    }

    pub fn set_should_fail(&self, fail: bool) {
        if let Ok(mut sf) = self.should_fail.lock() {
            *sf = fail;
        }
    }

    pub fn sent_notifications(&self) -> Vec<(String, String)> {
        self.notifications
            .lock()
            .map(|list| list.clone())
            .unwrap_or_default()
    }

    pub fn last_notification(&self) -> Option<(String, String)> {
        self.notifications
            .lock()
            .ok()
            .and_then(|list| list.last().cloned())
    }

    pub fn count(&self) -> usize {
        self.notifications
            .lock()
            .map(|list| list.len())
            .unwrap_or(0)
    }

    pub fn clear(&self) {
        if let Ok(mut list) = self.notifications.lock() {
            list.clear();
        }
    }
}

impl Notifier for MockNotifier {
    fn notify(&self, title: &str, body: &str) -> Result<(), NotificationError> {
        let fail = self.should_fail.lock().map(|f| *f).unwrap_or(false);
        if fail {
            return Err(NotificationError::CommandFailed {
                code: Some(1),
                stderr: "Mock command failure".to_string(),
            });
        }

        if let Ok(mut list) = self.notifications.lock() {
            list.push((title.to_string(), body.to_string()));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_word_notification_full() {
        let word = Word::new("こんにちは", "xin chào", "konnichiwa");
        let (title, body) = format_word_notification(&word);
        assert_eq!(title, "こんにちは");
        assert_eq!(body, "xin chào\n/[konnichiwa]/");
    }

    #[test]
    fn test_format_word_notification_missing_ipa() {
        let word = Word::new("ありがとう", "cảm ơn", "");
        let (title, body) = format_word_notification(&word);
        assert_eq!(title, "ありがとう");
        assert_eq!(body, "cảm ơn");
    }

    #[test]
    fn test_format_word_notification_missing_meaning() {
        let word = Word::new("test", "", "tɛst");
        let (title, body) = format_word_notification(&word);
        assert_eq!(title, "test");
        assert_eq!(body, "/[tɛst]/");
    }

    #[test]
    fn test_mock_notifier_flow() {
        let mock = MockNotifier::new();
        let word = Word::new("さく", "to bloom: nở hoa", "sakɯ");

        let result = mock.notify_word(&word);
        assert!(result.is_ok());
        assert_eq!(mock.count(), 1);

        let (title, body) = mock.last_notification().unwrap();
        assert_eq!(title, "さく");
        assert_eq!(body, "to bloom: nở hoa\n/[sakɯ]/");
    }

    #[test]
    fn test_mock_notifier_simulated_error() {
        let mock = MockNotifier::new();
        mock.set_should_fail(true);
        let word = Word::new("fail", "thất bại", "feɪl");

        let result = mock.notify_word(&word);
        assert!(result.is_err());
        assert_eq!(mock.count(), 0);
    }

    #[test]
    fn test_real_notifier_nonexistent_command_no_panic() {
        let notifier = RealNotifier::with_command("non_existent_command_12345");
        let word = Word::new("test", "thử nghiệm", "test");

        let result = notifier.notify_word(&word);
        assert!(
            result.is_err(),
            "Gọi command không tồn tại phải trả về Err chứ không được panic"
        );
        match result.unwrap_err() {
            NotificationError::ExecutionFailed(_) => {}
            other => panic!("Kỳ vọng ExecutionFailed, nhận được {:?}", other),
        }
    }

    #[test]
    fn test_real_notifier_failing_command_no_panic() {
        // 'false' command luôn trả về exit code 1
        let notifier = RealNotifier::with_command("false");
        let result = notifier.notify("title", "body");
        assert!(result.is_err());
        match result.unwrap_err() {
            NotificationError::CommandFailed { code, .. } => {
                assert_eq!(code, Some(1));
            }
            other => panic!("Kỳ vọng CommandFailed, nhận được {:?}", other),
        }
    }
}
