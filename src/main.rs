fn main() {
    // 1. Rustの変数はデフォルトで「変更不可（イミュータブル）」
    let x = 5;
    println!("x の値: {x}");

    // ↓ 下の行のコメントアウト（//）を外すとコンパイルエラーになります！
    // x = 6;

    // 2. 値を変更したいときは「mut」をつける
    let mut y = 10;
    println!("変更前の y: {y}");
    y = 20;
    println!("変更後の y: {y}");

    // 3. 型は自動推論されるが、明示もできる（Pythonの型ヒントに似ています）
    let lang: &str = "Rust";
    let version: f64 = 1.100;
    println!("{lang} バージョン {version}");
}

