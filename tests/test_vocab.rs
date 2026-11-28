use std::collections::HashSet;
use vocab_popup::vocab::{VocabCycle, Word, XorShift64, load_tsv_file, parse_tsv, shuffle_words};

#[test]
fn test_load_real_tsv_file() {
    let result = load_tsv_file("vocab/tu_vung.txt");
    assert!(result.is_ok(), "Đọc file vocab/tu_vung.txt phải thành công");
    let (words, warnings) = result.unwrap();

    // tu_vung.txt có 100 dòng gồm 1 header và 99 dòng từ vựng
    assert_eq!(words.len(), 99, "Số lượng từ phân tích được phải chính xác");
    assert!(
        warnings.is_empty(),
        "File tu_vung.txt chuẩn không được có cảnh báo thiếu cột"
    );

    // Kiểm tra ký tự Unicode tiếng Nhật và tiếng Việt và IPA
    let ai = words
        .iter()
        .find(|w| w.word == "あい")
        .expect("Tìm thấy あい");
    assert_eq!(ai.meaning, "love");
    assert_eq!(ai.ipa, "ai");

    let saku = words
        .iter()
        .find(|w| w.word == "さく")
        .expect("Tìm thấy さく");
    assert_eq!(saku.meaning, "to bloom: nở hoa");
    assert_eq!(saku.ipa, "sakɯ");
}

#[test]
fn test_tsv_empty_lines_and_headers() {
    let raw = "\n\nword\tmeaning\tipa\n\n\nう\t\tɯ\n\nえ\t\te\n\n";
    let (words, warnings) = parse_tsv(raw);
    assert!(warnings.is_empty());
    assert_eq!(words.len(), 2);
    assert_eq!(words[0].word, "う");
    assert_eq!(words[0].meaning, "");
    assert_eq!(words[0].ipa, "ɯ");
    assert_eq!(words[1].word, "え");
}

#[test]
fn test_tsv_warning_missing_columns() {
    let raw = "word\tmeaning\tipa\ntest_word\nvalid\tmean\tipa";
    let (words, warnings) = parse_tsv(raw);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("Dòng 2"));
    assert_eq!(words.len(), 2);
    assert_eq!(words[0].word, "test_word");
    assert_eq!(words[0].meaning, "");
    assert_eq!(words[0].ipa, "");
}

#[test]
fn test_xorshift64_properties() {
    let mut rng = XorShift64::new(777);
    let mut seen = HashSet::new();
    for _ in 0..10_000 {
        let val = rng.next_u64();
        seen.insert(val);
    }
    // Đảm bảo tính độc nhất cao trong 10,000 lần sinh ngẫu nhiên
    assert_eq!(seen.len(), 10_000);
}

#[test]
fn test_fisher_yates_distribution() {
    let original = vec![1, 2, 3, 4];
    let mut rng = XorShift64::new(100);

    let mut permutations = HashSet::new();
    for _ in 0..100 {
        let mut copy = original.clone();
        shuffle_words(&mut copy, &mut rng);
        permutations.insert(copy);
    }
    // 4! = 24 hoán vị, trong 100 lần thử ngẫu nhiên phải xuất hiện nhiều hoán vị khác nhau
    assert!(permutations.len() >= 15);
}

#[test]
fn test_vocab_cycle_no_boundary_duplicate_across_loops() {
    let (words, _) = load_tsv_file("vocab/tu_vung.txt").expect("Load vocab file");
    let mut cycle = VocabCycle::new(words, 123456);

    let total_samples = 500;
    let mut prev_word: Option<Word> = None;
    for step in 0..total_samples {
        let current = cycle.next_word().expect("Should have word");
        if let Some(prev) = prev_word {
            assert_ne!(
                prev, current,
                "Trùng từ giáp ranh hoặc liên tiếp tại bước {}: {:?}",
                step, current
            );
        }
        prev_word = Some(current);
    }
}
