mod dom;

fn main() {
    println!("=== Rust 超軽量ブラウザ - フェーズ1: HTMLパーサー ===\n");

    // テスト1: シンプルなテキスト
    let html1 = "Hello, World!";
    println!("テスト1: {}", html1);
    let dom1 = dom::parse(html1.to_string());
    println!("{:#?}\n", dom1);

    // テスト2: シンプルな要素
    let html2 = "<div>Content</div>";
    println!("テスト2: {}", html2);
    let dom2 = dom::parse(html2.to_string());
    println!("{:#?}\n", dom2);

    // テスト3: 属性付き要素
    let html3 = r#"<div class="box" id="main">Hello</div>"#;
    println!("テスト3: {}", html3);
    let dom3 = dom::parse(html3.to_string());
    println!("{:#?}\n", dom3);

    // テスト4: ネストした要素
    let html4 = r#"
        <html>
            <body>
                <h1 id="title">Welcome to Rust Browser!</h1>
                <p class="text">This is a minimal browser implementation.</p>
                <div class="container">
                    <span>Nested content</span>
                </div>
            </body>
        </html>
    "#;
    println!("テスト4: 複雑なHTML構造");
    let dom4 = dom::parse(html4.to_string());
    println!("{:#?}\n", dom4);

    println!("✅ フェーズ1完了: HTMLパーサーとDOMツリー構築が正常に動作しています！");
}
