use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

/// Đại diện cho một từ vựng
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word {
    pub word: String,
    pub meaning: String,
    pub ipa: String,
}

impl Word {
    pub fn new(word: impl Into<String>, meaning: impl Into<String>, ipa: impl Into<String>) -> Self {
        Self {
            word: word.into(),
            meaning: meaning.into(),
            ipa: ipa.into(),
        }
    }
}

/// Bộ sinh số ngẫu nhiên Xorshift64 độc lập không phụ thuộc thư viện ngoài
#[derive(Debug, Clone)]
pub struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    /// Tạo mới bộ sinh số ngẫu nhiên với seed.
    /// Nếu seed = 0, mặc định sử dụng hằng số chuẩn để tránh state = 0.
    pub fn new(seed: u64) -> Self {
        let state = if seed == 0 { 0x853c49e6748fea9b } else { seed };
        Self { state }
    }

    /// Sinh số ngẫu nhiên u64 tiếp theo
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Sinh số ngẫu nhiên trong khoảng nửa mở [0, bound)
    pub fn next_bounded(&mut self, bound: usize) -> usize {
        if bound <= 1 {
            return 0;
        }
        (self.next_u64() % (bound as u64)) as usize
    }
}

/// Thuật toán Fisher-Yates xáo trộn mảng `words` in-place sử dụng rng
pub fn shuffle_words<T>(items: &mut [T], rng: &mut XorShift64) {
    let n = items.len();
    if n <= 1 {
        return;
    }
    for i in (1..n).rev() {
        let j = rng.next_bounded(i + 1);
        items.swap(i, j);
    }
}

/// Đọc và phân tích cú pháp từ chuỗi TSV (hỗ trợ Unicode, bỏ header, bỏ dòng trống, cảnh báo dòng thiếu cột)
pub fn parse_tsv(content: &str) -> (Vec<Word>, Vec<String>) {
    let mut words = Vec::new();
    let mut warnings = Vec::new();

    let mut is_first_line = true;
    for (line_idx, line) in content.lines().enumerate() {
        let line_num = line_idx + 1;
        let trimmed = line.trim();

        // Bỏ qua dòng trống hoàn toàn
        if trimmed.is_empty() {
            continue;
        }

        // Bỏ qua dòng header đầu tiên
        if is_first_line {
            is_first_line = false;
            let lower = trimmed.to_lowercase();
            // Nếu dòng đầu là header tiêu chuẩn (bắt đầu bằng word\t)
            if lower.starts_with("word\t") || lower == "word" {
                continue;
            }
        }

        // Tách các cột theo tab
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 3 {
            let warn = format!(
                "Dòng {}: Thiếu cột (tìm thấy {} cột, kỳ vọng tối thiểu 3 cột): {:?}",
                line_num,
                parts.len(),
                line
            );
            eprintln!("[CẢNH BÁO] {}", warn);
            warnings.push(warn);
        }

        let word = parts.first().unwrap_or(&"").trim().to_string();
        let meaning = parts.get(1).unwrap_or(&"").trim().to_string();
        let ipa = parts.get(2).unwrap_or(&"").trim().to_string();

        if !word.is_empty() || !meaning.is_empty() || !ipa.is_empty() {
            words.push(Word { word, meaning, ipa });
        }
    }

    (words, warnings)
}

/// Tải từ vựng từ file đường dẫn path
pub fn load_tsv_file<P: AsRef<Path>>(path: P) -> io::Result<(Vec<Word>, Vec<String>)> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut content = String::new();
    for line in reader.lines() {
        let l = line?;
        content.push_str(&l);
        content.push('\n');
    }
    Ok(parse_tsv(&content))
}

/// Vòng lặp quản lý danh sách từ vựng được xáo trộn vô tận.
/// Đảm bảo không trùng từ giáp ranh giữa các vòng lặp (vòng trước kết thúc bằng từ nào
/// thì vòng sau không bắt đầu bằng từ đó).
#[derive(Debug, Clone)]
pub struct VocabCycle {
    original_words: Vec<Word>,
    current_deck: Vec<Word>,
    cursor: usize,
    last_word: Option<Word>,
    rng: XorShift64,
}

impl VocabCycle {
    pub fn new(words: Vec<Word>, seed: u64) -> Self {
        let mut cycle = Self {
            original_words: words,
            current_deck: Vec::new(),
            cursor: 0,
            last_word: None,
            rng: XorShift64::new(seed),
        };
        cycle.refill_and_shuffle();
        cycle
    }

    /// Lấy tổng số từ gốc
    pub fn total_words(&self) -> usize {
        self.original_words.len()
    }

    /// Lấy từ tiếp theo trong chu trình. Trả về None nếu danh sách từ rỗng.
    pub fn next_word(&mut self) -> Option<Word> {
        if self.original_words.is_empty() {
            return None;
        }

        if self.cursor >= self.current_deck.len() {
            self.refill_and_shuffle();
        }

        if self.cursor < self.current_deck.len() {
            let word = self.current_deck[self.cursor].clone();
            self.cursor += 1;
            self.last_word = Some(word.clone());
            Some(word)
        } else {
            None
        }
    }

    /// Nạp lại lượt xáo trộn mới và đảm bảo phần tử đầu tiên không trùng với phần tử cuối cùng của lượt trước
    fn refill_and_shuffle(&mut self) {
        if self.original_words.is_empty() {
            self.current_deck.clear();
            self.cursor = 0;
            return;
        }

        self.current_deck = self.original_words.clone();
        shuffle_words(&mut self.current_deck, &mut self.rng);

        // Kiểm tra điều kiện giáp ranh: Nếu có hơn 1 phần tử và phần tử đầu tiên của lượt mới trùng với từ cuối cùng của lượt trước
        if self.current_deck.len() > 1 {
            if let Some(ref last) = self.last_word {
                if &self.current_deck[0] == last {
                    // Chọn một vị trí ngẫu nhiên từ 1..len để hoán đổi
                    let swap_idx = 1 + self.rng.next_bounded(self.current_deck.len() - 1);
                    self.current_deck.swap(0, swap_idx);
                }
            }
        }

        self.cursor = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xorshift64_deterministic() {
        let mut rng1 = XorShift64::new(12345);
        let mut rng2 = XorShift64::new(12345);
        for _ in 0..100 {
            assert_eq!(rng1.next_u64(), rng2.next_u64());
        }
    }

    #[test]
    fn test_xorshift64_bounded() {
        let mut rng = XorShift64::new(42);
        for _ in 0..1000 {
            let val = rng.next_bounded(10);
            assert!(val < 10);
        }
        assert_eq!(rng.next_bounded(0), 0);
        assert_eq!(rng.next_bounded(1), 0);
    }

    #[test]
    fn test_shuffle_words() {
        let mut items = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        let original = items.clone();
        let mut rng = XorShift64::new(999);
        shuffle_words(&mut items, &mut rng);
        assert_eq!(items.len(), original.len());
        assert_ne!(items, original);
        let mut sorted = items.clone();
        sorted.sort();
        assert_eq!(sorted, vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    }

    #[test]
    fn test_parse_tsv_with_unicode_and_header() {
        let content = "word\tmeaning\tipa\n\
                       あい\tlove\tai\n\
                       \n\
                       さく\tto bloom: nở hoa\tsakɯ\n";
        let (words, warnings) = parse_tsv(content);
        assert!(warnings.is_empty());
        assert_eq!(words.len(), 2);
        assert_eq!(words[0].word, "あい");
        assert_eq!(words[0].meaning, "love");
        assert_eq!(words[0].ipa, "ai");
        assert_eq!(words[1].word, "さく");
        assert_eq!(words[1].meaning, "to bloom: nở hoa");
        assert_eq!(words[1].ipa, "sakɯ");
    }

    #[test]
    fn test_parse_tsv_missing_columns() {
        let content = "word\tmeaning\tipa\n\
                       か\tmosquito\n\
                       き\n";
        let (words, warnings) = parse_tsv(content);
        assert_eq!(warnings.len(), 2);
        assert_eq!(words.len(), 2);
        assert_eq!(words[0].word, "か");
        assert_eq!(words[0].meaning, "mosquito");
        assert_eq!(words[0].ipa, "");
        assert_eq!(words[1].word, "き");
        assert_eq!(words[1].meaning, "");
        assert_eq!(words[1].ipa, "");
    }

    #[test]
    fn test_vocab_cycle_boundary_no_duplicate() {
        let words = vec![
            Word::new("w1", "m1", "p1"),
            Word::new("w2", "m2", "p2"),
            Word::new("w3", "m3", "p3"),
        ];

        let mut cycle = VocabCycle::new(words, 42);
        let mut previous: Option<Word> = None;

        // Chạy qua 50 chu kỳ (150 từ) để kiểm tra không bao giờ có 2 từ liên tiếp giống nhau
        for _ in 0..150 {
            let current = cycle.next_word().expect("should return word");
            if let Some(prev) = previous {
                assert_ne!(
                    prev, current,
                    "Từ giáp ranh hoặc liên tiếp không được trùng lặp: {:?}",
                    current
                );
            }
            previous = Some(current);
        }
    }
}
