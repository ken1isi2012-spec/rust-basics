fn main() {
    // 1. 所有権の移動（Move）
    let s1 = String::from("こんにちは、Rust!");
    let s2 = s1; // ここでデータの「所有権」が s1 から s2 へ移動する！

    // ↓ s1 はもう持ち主ではないので、下の行のコメントを外すとエラーになります
    // println!("{s1}");
    println!("s2 の中身: {s2}");

    // 2. 所有権を渡さずに「貸し出す（借用: &）」
    // 変数名の前に「&」をつけると、所有権を奪わずに中身だけ見せてあげられる
    let len = calculate_length(&s2);
    println!("「{s2}」の文字数（バイト数）は {len} です");
}

// 引数に「&String」と書くことで、所有権をもらわずに借りて読むだけの関数になる
fn calculate_length(s: &String) -> usize {
    s.len()
} // ここで s の貸し出し期間が終了（元の s2 はそのまま生き残る）

