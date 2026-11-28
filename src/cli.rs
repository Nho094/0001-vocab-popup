use std::env;
use std::fmt;
use std::path::PathBuf;

/// Cấu hình các tham số chạy của ứng dụng vocab-popup
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Đường dẫn tới file TSV chứa từ vựng
    pub file: PathBuf,
    /// Chỉ phát 1 từ (hoặc 1 đợt burst) rồi thoát
    pub once: bool,
    /// Chế độ in ra terminal thay vì gọi notifier thật
    pub dry_run: bool,
    /// Khoảng cách thời gian giữa các lần phát từ vựng (tính bằng giây)
    pub interval: u64,
    /// Số lượng từ vựng phát liên tiếp trong mỗi đợt (burst)
    pub burst: usize,
    /// Khoảng cách thời gian giữa các từ trong cùng một đợt burst (tính bằng giây)
    pub burst_gap: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            file: PathBuf::from("vocab/tu_vung.txt"),
            once: false,
            dry_run: false,
            interval: 300,
            burst: 1,
            burst_gap: 3,
        }
    }
}

/// Các lỗi có thể xảy ra khi phân tích tham số dòng lệnh
#[derive(Debug, PartialEq, Eq)]
pub enum CliError {
    MissingArgument(String),
    InvalidArgument {
        flag: String,
        value: String,
        reason: String,
    },
    UnknownOption(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingArgument(flag) => write!(f, "Missing argument for option '{flag}'"),
            Self::InvalidArgument {
                flag,
                value,
                reason,
            } => {
                write!(f, "Invalid value '{value}' for option '{flag}': {reason}")
            }
            Self::UnknownOption(opt) => write!(f, "Unknown option '{opt}'"),
        }
    }
}

impl std::error::Error for CliError {}

/// Kết quả phân tích cú pháp CLI:
/// - Ok(None): Hiển thị trợ giúp (--help) và kết thúc bình thường
/// - Ok(Some(Config)): Cấu hình hợp lệ để chạy chương trình
/// - Err(CliError): Tham số không hợp lệ
pub fn parse_args<I, T>(args: I) -> Result<Option<Config>, CliError>
where
    I: IntoIterator<Item = T>,
    T: Into<String>,
{
    let args_vec: Vec<String> = args.into_iter().map(Into::into).collect();
    // Bỏ qua arg0 (tên binary) nếu danh sách truyền vào bao gồm cả arg0
    // Lưu ý: nếu gọi parse_args_from_env thì arg0 đã được skip hoặc truyền vào toàn bộ.
    // Để linh hoạt cho test, nếu arg đầu tiên không bắt đầu bằng '-' và không phải giá trị đi kèm,
    // hãy kiểm tra ngữ cảnh. Chuẩn nhất: truyền danh sách các tham số (không gồm arg0) vào parse_args,
    // hoặc quy ước parse_args nhận slice các args thực sự.
    // Tuy nhiên để tiện cho cả hai, hàm `parse_args` này sẽ parse danh sách các arguments!
    let mut config = Config::default();
    let mut idx = 0;

    while idx < args_vec.len() {
        let arg = &args_vec[idx];
        match arg.as_str() {
            "-h" | "--help" => {
                return Ok(None);
            }
            "--file" => {
                idx += 1;
                if idx >= args_vec.len() {
                    return Err(CliError::MissingArgument("--file".to_string()));
                }
                config.file = PathBuf::from(&args_vec[idx]);
            }
            arg if arg.starts_with("--file=") => {
                let val = &arg["--file=".len()..];
                config.file = PathBuf::from(val);
            }
            "--once" => {
                config.once = true;
            }
            "--dry-run" => {
                config.dry_run = true;
            }
            "--interval" => {
                idx += 1;
                if idx >= args_vec.len() {
                    return Err(CliError::MissingArgument("--interval".to_string()));
                }
                let val_str = &args_vec[idx];
                match val_str.parse::<u64>() {
                    Ok(val) => config.interval = val,
                    Err(_) => {
                        return Err(CliError::InvalidArgument {
                            flag: "--interval".to_string(),
                            value: val_str.clone(),
                            reason: "must be an unsigned integer".to_string(),
                        });
                    }
                }
            }
            arg if arg.starts_with("--interval=") => {
                let val_str = &arg["--interval=".len()..];
                match val_str.parse::<u64>() {
                    Ok(val) => config.interval = val,
                    Err(_) => {
                        return Err(CliError::InvalidArgument {
                            flag: "--interval".to_string(),
                            value: val_str.to_string(),
                            reason: "must be an unsigned integer".to_string(),
                        });
                    }
                }
            }
            "--burst" => {
                idx += 1;
                if idx >= args_vec.len() {
                    return Err(CliError::MissingArgument("--burst".to_string()));
                }
                let val_str = &args_vec[idx];
                match val_str.parse::<usize>() {
                    Ok(val) if val > 0 => config.burst = val,
                    Ok(_) => {
                        return Err(CliError::InvalidArgument {
                            flag: "--burst".to_string(),
                            value: val_str.clone(),
                            reason: "burst count must be at least 1".to_string(),
                        });
                    }
                    Err(_) => {
                        return Err(CliError::InvalidArgument {
                            flag: "--burst".to_string(),
                            value: val_str.clone(),
                            reason: "must be a positive integer".to_string(),
                        });
                    }
                }
            }
            arg if arg.starts_with("--burst=") => {
                let val_str = &arg["--burst=".len()..];
                match val_str.parse::<usize>() {
                    Ok(val) if val > 0 => config.burst = val,
                    Ok(_) => {
                        return Err(CliError::InvalidArgument {
                            flag: "--burst".to_string(),
                            value: val_str.to_string(),
                            reason: "burst count must be at least 1".to_string(),
                        });
                    }
                    Err(_) => {
                        return Err(CliError::InvalidArgument {
                            flag: "--burst".to_string(),
                            value: val_str.to_string(),
                            reason: "must be a positive integer".to_string(),
                        });
                    }
                }
            }
            "--burst-gap" => {
                idx += 1;
                if idx >= args_vec.len() {
                    return Err(CliError::MissingArgument("--burst-gap".to_string()));
                }
                let val_str = &args_vec[idx];
                match val_str.parse::<u64>() {
                    Ok(val) => config.burst_gap = val,
                    Err(_) => {
                        return Err(CliError::InvalidArgument {
                            flag: "--burst-gap".to_string(),
                            value: val_str.clone(),
                            reason: "must be an unsigned integer".to_string(),
                        });
                    }
                }
            }
            arg if arg.starts_with("--burst-gap=") => {
                let val_str = &arg["--burst-gap=".len()..];
                match val_str.parse::<u64>() {
                    Ok(val) => config.burst_gap = val,
                    Err(_) => {
                        return Err(CliError::InvalidArgument {
                            flag: "--burst-gap".to_string(),
                            value: val_str.to_string(),
                            reason: "must be an unsigned integer".to_string(),
                        });
                    }
                }
            }
            other => {
                return Err(CliError::UnknownOption(other.to_string()));
            }
        }
        idx += 1;
    }

    Ok(Some(config))
}

/// Trả về chuỗi hướng dẫn sử dụng (help text)
pub fn help_message() -> &'static str {
    "vocab-popup - Popup flashcard nhắc từ vựng trên Linux desktop\n\n\
    CÁCH DÙNG:\n    \
      vocab-popup [TÙY CHỌN]\n\n\
    TÙY CHỌN:\n    \
      --file <PATH>        Đường dẫn file TSV từ vựng (mặc định: vocab/tu_vung.txt)\n    \
      --interval <SECS>    Khoảng thời gian chờ giữa các lần nhắc từ (mặc định: 300s)\n    \
      --burst <COUNT>      Số từ vựng phát liên tiếp mỗi đợt (mặc định: 1)\n    \
      --burst-gap <SECS>   Khoảng cách giữa các từ trong đợt burst (mặc định: 3s)\n    \
      --once               Chỉ phát 1 lượt từ vựng rồi thoát ngay\n    \
      --dry-run            Chế độ chạy thử in ra terminal, không gửi thông báo GUI thật\n    \
      -h, --help           Hiển thị trợ giúp này và thoát"
}

/// Thuận tiện đọc các tham số từ dòng lệnh hệ thống std::env::args()
pub fn parse_from_env() -> Result<Option<Config>, CliError> {
    let args: Vec<String> = env::args().skip(1).collect();
    parse_args(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_defaults() {
        let args: Vec<&str> = vec![];
        let res = parse_args(args).unwrap();
        assert_eq!(res, Some(Config::default()));
    }

    #[test]
    fn test_parse_help() {
        assert_eq!(parse_args(vec!["--help"]).unwrap(), None);
        assert_eq!(parse_args(vec!["-h"]).unwrap(), None);
    }

    #[test]
    fn test_parse_flags() {
        let args = vec![
            "--file",
            "custom.tsv",
            "--once",
            "--dry-run",
            "--interval",
            "60",
            "--burst",
            "3",
            "--burst-gap",
            "2",
        ];
        let cfg = parse_args(args).unwrap().unwrap();
        assert_eq!(cfg.file, PathBuf::from("custom.tsv"));
        assert!(cfg.once);
        assert!(cfg.dry_run);
        assert_eq!(cfg.interval, 60);
        assert_eq!(cfg.burst, 3);
        assert_eq!(cfg.burst_gap, 2);
    }

    #[test]
    fn test_parse_equals_syntax() {
        let args = vec![
            "--file=data.tsv",
            "--interval=120",
            "--burst=2",
            "--burst-gap=5",
        ];
        let cfg = parse_args(args).unwrap().unwrap();
        assert_eq!(cfg.file, PathBuf::from("data.tsv"));
        assert_eq!(cfg.interval, 120);
        assert_eq!(cfg.burst, 2);
        assert_eq!(cfg.burst_gap, 5);
    }

    #[test]
    fn test_parse_missing_arg() {
        let res = parse_args(vec!["--file"]);
        assert_eq!(res, Err(CliError::MissingArgument("--file".to_string())));

        let res = parse_args(vec!["--interval"]);
        assert_eq!(
            res,
            Err(CliError::MissingArgument("--interval".to_string()))
        );
    }

    #[test]
    fn test_parse_invalid_values() {
        let res = parse_args(vec!["--interval", "not_a_number"]);
        assert!(matches!(res, Err(CliError::InvalidArgument { .. })));

        let res = parse_args(vec!["--burst", "0"]);
        assert!(matches!(res, Err(CliError::InvalidArgument { .. })));
    }

    #[test]
    fn test_parse_unknown_option() {
        let res = parse_args(vec!["--unknown"]);
        assert_eq!(res, Err(CliError::UnknownOption("--unknown".to_string())));
    }
}
