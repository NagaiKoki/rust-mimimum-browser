# 超軽量ブラウザ - 詳細タスクリスト

このドキュメントでは、各フェーズの具体的な実装タスクをチェックリスト形式で記載します。

---

## フェーズ1: HTMLパーサーとDOMツリー

### タスク1.1: DOM基本構造の実装

- [ ] `src/dom.rs` ファイルを作成
- [ ] `NodeType` enumを定義
  - [ ] `Text(String)` バリアントを追加
  - [ ] `Element(ElementData)` バリアントを追加
  - [ ] `Comment(String)` バリアントを追加（オプション）
- [ ] `ElementData` 構造体を定義
  - [ ] `tag_name: String` フィールド
  - [ ] `attributes: HashMap<String, String>` フィールド
- [ ] `Node` 構造体を定義
  - [ ] `node_type: NodeType` フィールド
  - [ ] `children: Vec<Node>` フィールド
- [ ] ヘルパー関数を実装
  - [ ] `text(data: String) -> Node`
  - [ ] `elem(name: String, attrs: HashMap<String, String>, children: Vec<Node>) -> Node`

**期待される成果物**:
```rust
// 手動でDOMツリーを構築できる
let node = elem("div".to_string(), HashMap::new(), vec![
    text("Hello, World!".to_string())
]);
```

### タスク1.2: HTMLパーサーの基礎実装

- [ ] `Parser` 構造体を作成
  - [ ] `pos: usize` (現在の位置)
  - [ ] `input: String` (入力HTML文字列)
- [ ] 基本的なユーティリティメソッドを実装
  - [ ] `next_char() -> char` - 次の文字を返す
  - [ ] `starts_with(&str) -> bool` - 文字列で始まるかチェック
  - [ ] `eof() -> bool` - 入力の終わりかチェック
  - [ ] `consume_char() -> char` - 文字を消費して返す
  - [ ] `consume_while<F>(&mut self, test: F) -> String` - 条件を満たす間消費
- [ ] `parse_html(source: String) -> Node` エントリーポイント関数を作成

**テストケース**:
```rust
#[test]
fn test_parser_basics() {
    let mut parser = Parser { pos: 0, input: "hello".to_string() };
    assert_eq!(parser.next_char(), 'h');
    assert_eq!(parser.consume_char(), 'h');
    assert_eq!(parser.pos, 1);
}
```

### タスク1.3: タグ名のパース

- [ ] `parse_tag_name() -> String` メソッドを実装
  - [ ] 英数字とハイフンを許可
  - [ ] 小文字に正規化
- [ ] テストを作成
  - [ ] `div` をパース
  - [ ] `my-component` をパース
  - [ ] `H1` を `h1` に正規化

### タスク1.4: 属性のパース

- [ ] `parse_attr() -> (String, String)` メソッドを実装
  - [ ] 属性名をパース
  - [ ] `=` をスキップ
  - [ ] 引用符で囲まれた値をパース
- [ ] `parse_attributes() -> HashMap<String, String>` メソッドを実装
  - [ ] 空白をスキップ
  - [ ] 複数の属性をパース
  - [ ] `>` または `/` で終了
- [ ] テストを作成
  - [ ] `class="box"` をパース
  - [ ] `id="main" class="container"` をパース

**期待される出力**:
```rust
// <div class="box" id="main">
let attrs = parse_attributes();
assert_eq!(attrs.get("class"), Some(&"box".to_string()));
assert_eq!(attrs.get("id"), Some(&"main".to_string()));
```

### タスク1.5: 要素のパース

- [ ] `parse_element() -> Node` メソッドを実装
  - [ ] `<` をスキップ
  - [ ] タグ名をパース
  - [ ] 属性をパース
  - [ ] 自己閉じタグ `/>` をチェック
  - [ ] そうでない場合、`>` をスキップして子要素をパース
  - [ ] 閉じタグ `</tag_name>` をパース
- [ ] `parse_nodes() -> Vec<Node>` メソッドを実装
  - [ ] 複数の子ノードをパース
  - [ ] テキストと要素を区別

### タスク1.6: テキストノードのパース

- [ ] `parse_text() -> Node` メソッドを実装
  - [ ] `<` が出現するまで文字を消費
  - [ ] 空白のトリム（オプション）
- [ ] テストを作成
  - [ ] `Hello World` をパース
  - [ ] `  Text with spaces  ` をパース

### タスク1.7: 統合とテスト

- [ ] `parse_node() -> Node` メソッドを実装
  - [ ] `<` で始まる場合は要素をパース
  - [ ] それ以外はテキストをパース
- [ ] エンドツーエンドテストを作成
  - [ ] `<html><body><h1>Title</h1><p>Text</p></body></html>` をパース
  - [ ] ネストした要素を検証
  - [ ] 属性を検証
- [ ] `main.rs` から呼び出して動作確認
  - [ ] パース結果を `{:#?}` で出力

**成果確認**:
```rust
let html = r#"
<html>
    <body>
        <h1 id="title">Welcome</h1>
        <p class="text">Hello, World!</p>
    </body>
</html>
"#;
let dom = parse_html(html.to_string());
println!("{:#?}", dom);
```

---

## フェーズ2: CSSパーサーとスタイルツリー

### タスク2.1: CSS基本構造の実装

- [ ] `src/css.rs` ファイルを作成
- [ ] `Stylesheet` 構造体を定義
  - [ ] `rules: Vec<Rule>` フィールド
- [ ] `Rule` 構造体を定義
  - [ ] `selectors: Vec<Selector>` フィールド
  - [ ] `declarations: Vec<Declaration>` フィールド
- [ ] `Selector` enumを定義
  - [ ] `Simple(SimpleSelector)` バリアント
- [ ] `SimpleSelector` 構造体を定義
  - [ ] `tag_name: Option<String>`
  - [ ] `id: Option<String>`
  - [ ] `class: Vec<String>`
- [ ] `Declaration` 構造体を定義
  - [ ] `name: String`
  - [ ] `value: Value`
- [ ] `Value` enumを定義
  - [ ] `Keyword(String)`
  - [ ] `Length(f32, Unit)` - px, em等
  - [ ] `ColorValue(Color)`
- [ ] `Color` 構造体を定義
  - [ ] `r: u8, g: u8, b: u8, a: u8`

### タスク2.2: CSSパーサーの基礎

- [ ] `Parser` 構造体を作成（HTML Parserと同様）
  - [ ] `pos: usize`
  - [ ] `input: String`
- [ ] 基本ユーティリティを実装
  - [ ] `consume_whitespace()`
  - [ ] `consume_while<F>(&mut self, test: F) -> String`
  - [ ] `parse_identifier() -> String`
- [ ] `parse_css(source: String) -> Stylesheet` エントリーポイント

### タスク2.3: セレクターのパース

- [ ] `parse_simple_selector() -> SimpleSelector` を実装
  - [ ] タグ名をパース（例: `div`）
  - [ ] IDをパース（例: `#main`）
  - [ ] クラスをパース（例: `.box`, `.box.highlight`）
- [ ] `parse_selectors() -> Vec<Selector>` を実装
  - [ ] カンマ区切りの複数セレクターをパース
- [ ] テストを作成
  - [ ] `div` をパース
  - [ ] `#main` をパース
  - [ ] `.box` をパース
  - [ ] `div.box#main` をパース
  - [ ] `h1, h2, h3` をパース

**期待される出力**:
```rust
// div.box#main
let selector = parse_simple_selector();
assert_eq!(selector.tag_name, Some("div".to_string()));
assert_eq!(selector.id, Some("main".to_string()));
assert!(selector.class.contains(&"box".to_string()));
```

### タスク2.4: プロパティと値のパース

- [ ] `parse_declaration() -> Declaration` を実装
  - [ ] プロパティ名をパース
  - [ ] `:` をスキップ
  - [ ] 値をパース
  - [ ] `;` をスキップ
- [ ] `parse_value() -> Value` を実装
  - [ ] キーワード（例: `auto`, `none`）
  - [ ] 長さ（例: `10px`, `2em`）
  - [ ] 色（例: `#ff0000`, `rgb(255,0,0)`）
- [ ] `parse_length() -> (f32, Unit)` を実装
- [ ] `parse_color() -> Color` を実装
  - [ ] 16進数カラー `#RRGGBB`
  - [ ] 16進数省略形 `#RGB`
- [ ] テストを作成

### タスク2.5: ルールのパース

- [ ] `parse_rule() -> Rule` を実装
  - [ ] セレクターをパース
  - [ ] `{` をスキップ
  - [ ] 宣言をパース
  - [ ] `}` をスキップ
- [ ] `parse_rules() -> Vec<Rule>` を実装
  - [ ] 複数のルールをパース
  - [ ] 空白とコメントをスキップ
- [ ] 統合テスト
  - [ ] 完全なCSSをパース

**テストケース**:
```rust
let css = r#"
div.box {
    width: 100px;
    height: 50px;
    background-color: #ff0000;
}
#main {
    margin: 10px;
}
"#;
let stylesheet = parse_css(css.to_string());
assert_eq!(stylesheet.rules.len(), 2);
```

### タスク2.6: スタイルマッチング

- [ ] `src/style.rs` ファイルを作成
- [ ] `matches(elem: &ElementData, selector: &Selector) -> bool` を実装
  - [ ] タグ名をチェック
  - [ ] IDをチェック
  - [ ] クラスをチェック
- [ ] `Specificity` 型を定義 `(usize, usize, usize)`
  - [ ] (id数, class数, tag数)
- [ ] `specificity(selector: &Selector) -> Specificity` を実装
- [ ] テストを作成

### タスク2.7: スタイルツリー構築

- [ ] `PropertyMap` 型エイリアスを定義 `HashMap<String, Value>`
- [ ] `StyledNode` 構造体を定義
  - [ ] `node: &Node`
  - [ ] `specified_values: PropertyMap`
  - [ ] `children: Vec<StyledNode>`
- [ ] `matching_rules` 関数を実装
  - [ ] ノードにマッチするルールを検索
  - [ ] 詳細度でソート
- [ ] `specified_values` 関数を実装
  - [ ] マッチするルールから値を抽出
  - [ ] カスケーディングを適用
- [ ] `style_tree` 関数を実装
  - [ ] DOMツリーを再帰的に走査
  - [ ] 各ノードにスタイルを適用
- [ ] テストを作成

**成果確認**:
```rust
let html = r#"<div class="box">Content</div>"#;
let css = r#".box { width: 100px; color: #ff0000; }"#;
let dom = parse_html(html.to_string());
let stylesheet = parse_css(css.to_string());
let styled = style_tree(&dom, &stylesheet);
// styled.specified_values に width と color が含まれることを確認
```

### タスク2.8: 統合とmainからの呼び出し

- [ ] `main.rs` を更新
  - [ ] HTMLとCSSをパース
  - [ ] スタイルツリーを構築
  - [ ] 結果を出力して確認
- [ ] サンプルHTMLとCSSを `examples/` に作成
- [ ] ドキュメントを更新

---

## フェーズ3: レイアウトエンジン

### タスク3.1: ボックスモデルの定義

- [ ] `src/layout.rs` ファイルを作成
- [ ] `Dimensions` 構造体を定義
  - [ ] `content: Rect`
  - [ ] `padding: EdgeSizes`
  - [ ] `border: EdgeSizes`
  - [ ] `margin: EdgeSizes`
- [ ] `Rect` 構造体を定義
  - [ ] `x: f32, y: f32, width: f32, height: f32`
- [ ] `EdgeSizes` 構造体を定義
  - [ ] `left: f32, right: f32, top: f32, bottom: f32`
- [ ] `BoxType` enumを定義
  - [ ] `BlockNode`
  - [ ] `InlineNode`
  - [ ] `AnonymousBlock`
- [ ] `LayoutBox` 構造体を定義
  - [ ] `dimensions: Dimensions`
  - [ ] `box_type: BoxType`
  - [ ] `children: Vec<LayoutBox>`

### タスク3.2: スタイルからレイアウトツリーへの変換

- [ ] `build_layout_tree(styled_node: &StyledNode) -> LayoutBox` を実装
- [ ] `get_display(node: &StyledNode) -> Display` ヘルパーを実装
  - [ ] `display` プロパティを確認
  - [ ] デフォルトは `inline`
- [ ] `Display` enumを定義
  - [ ] `Block, Inline, None`
- [ ] インライン要素の処理
  - [ ] 連続するインライン要素を匿名ブロックにラップ
- [ ] テストを作成

### タスク3.3: 幅の計算

- [ ] `calculate_block_width(layout_box: &mut LayoutBox, containing_block: &Dimensions)` を実装
  - [ ] `width` プロパティを取得
  - [ ] `auto` の場合、残りのスペースを使用
  - [ ] `margin-left`, `margin-right` を計算
  - [ ] `padding`, `border` を計算
  - [ ] 合計が親の幅を超えない
- [ ] オーバーコンストレインの処理
  - [ ] `margin-right` を調整
- [ ] テストを作成

**計算式**:
```
total = margin-left + border-left + padding-left +
        width +
        padding-right + border-right + margin-right
total == containing_block.content.width
```

### タスク3.4: ブロックレイアウトの位置計算

- [ ] `calculate_block_position(layout_box: &mut LayoutBox, containing_block: &Dimensions)` を実装
  - [ ] `x` = 親の x + margin-left + border-left + padding-left
  - [ ] `y` = 親の y + 親の高さ + margin-top + border-top + padding-top
- [ ] エッジサイズを適用
- [ ] テストを作成

### タスク3.5: 子要素のレイアウト

- [ ] `layout_block_children(layout_box: &mut LayoutBox)` を実装
  - [ ] 各子要素に対して:
    - [ ] レイアウトを計算
    - [ ] 親の高さを更新（子の高さ + margin）
- [ ] 再帰的にレイアウト
- [ ] テストを作成

### タスク3.6: 高さの計算

- [ ] `calculate_block_height(layout_box: &mut LayoutBox)` を実装
  - [ ] `height` プロパティが指定されている場合、使用
  - [ ] そうでない場合、子要素の合計高さを使用
  - [ ] padding と border を追加
- [ ] テストを作成

### タスク3.7: レイアウト計算の統合

- [ ] `layout(layout_box: &mut LayoutBox, containing_block: Dimensions)` を実装
  - [ ] ボックスタイプで分岐
    - [ ] `Block`: ブロックレイアウトを計算
    - [ ] `Inline`: インラインレイアウト（簡略版）
    - [ ] `Anonymous`: 子要素のみレイアウト
- [ ] ブロックレイアウトの統合
  - [ ] 幅を計算
  - [ ] 位置を計算
  - [ ] 子要素をレイアウト
  - [ ] 高さを計算
- [ ] テストケースを作成

### タスク3.8: インラインレイアウト（簡略版）

- [ ] インライン要素を単純な行として扱う
  - [ ] 水平に配置
  - [ ] 折り返しなし（最初のバージョン）
- [ ] 行の高さを計算
- [ ] テストを作成

### タスク3.9: 統合テスト

- [ ] エンドツーエンドテストを作成
  - [ ] HTML + CSS → DOM → スタイルツリー → レイアウトツリー
  - [ ] 各要素の位置とサイズを検証
- [ ] `main.rs` から呼び出し
  - [ ] ビューポートサイズを指定（800x600等）
  - [ ] レイアウト結果を出力

**成果確認**:
```rust
let viewport = Dimensions {
    content: Rect { x: 0.0, y: 0.0, width: 800.0, height: 600.0 },
    padding: Default::default(),
    border: Default::default(),
    margin: Default::default(),
};
let mut layout_tree = build_layout_tree(&styled_tree);
layout(&mut layout_tree, viewport);
println!("Layout: {:#?}", layout_tree);
```

---

## フェーズ4: レンダリングエンジン

### タスク4.1: ディスプレイリストの定義

- [ ] `src/render.rs` ファイルを作成
- [ ] `DisplayCommand` enumを定義
  - [ ] `SolidColor(Color, Rect)` - 単色の矩形
  - [ ] `Text(String, Rect, Color)` - テキスト（オプション）
- [ ] `DisplayList` 型エイリアスを定義 `Vec<DisplayCommand>`
- [ ] `build_display_list(layout_root: &LayoutBox) -> DisplayList` を実装

### タスク4.2: ディスプレイリストの生成

- [ ] `render_layout_box(layout_box: &LayoutBox, display_list: &mut DisplayList)` を実装
  - [ ] 背景を描画
  - [ ] ボーダーを描画（オプション）
  - [ ] 子要素を再帰的に描画
- [ ] `render_background(layout_box: &LayoutBox, display_list: &mut DisplayList)` を実装
  - [ ] `background-color` を取得
  - [ ] `SolidColor` コマンドを追加
- [ ] `render_borders` を実装（オプション）
- [ ] テストを作成

### タスク4.3: Canvas（ピクセルバッファ）の実装

- [ ] `Canvas` 構造体を定義
  - [ ] `pixels: Vec<Color>`
  - [ ] `width: usize`
  - [ ] `height: usize`
- [ ] `Canvas::new(width: usize, height: usize) -> Canvas` を実装
  - [ ] 白色でピクセルを初期化
- [ ] `paint_item(&mut self, item: &DisplayCommand)` を実装
  - [ ] `SolidColor` の場合、矩形を塗りつぶす
- [ ] `paint(&mut self, display_list: &DisplayList)` を実装
  - [ ] 各コマンドを描画
- [ ] ヘルパーメソッド
  - [ ] `paint_rect(&mut self, rect: &Rect, color: &Color)`

### タスク4.4: GUIウィンドウの実装

- [ ] `Cargo.toml` に依存関係を追加
  ```toml
  [dependencies]
  minifb = "0.25"
  ```
- [ ] `src/window.rs` ファイルを作成
- [ ] `create_window(width: usize, height: usize, title: &str) -> Window` を実装
  - [ ] `minifb::Window` を作成
  - [ ] オプションを設定
- [ ] `Canvas` から `minifb` 用のバッファに変換
  - [ ] `Color` を `u32` に変換（RGB）
  - [ ] `to_rgba_buffer(&self) -> Vec<u32>`
- [ ] イベントループを実装
  - [ ] ウィンドウを更新
  - [ ] キー入力を処理
  - [ ] 閉じるボタンで終了

### タスク4.5: 統合とテスト

- [ ] `main.rs` を更新
  - [ ] HTML + CSS をパース
  - [ ] スタイルツリーを構築
  - [ ] レイアウトを計算
  - [ ] ディスプレイリストを生成
  - [ ] キャンバスに描画
  - [ ] ウィンドウに表示
- [ ] テストHTMLを作成
  ```html
  <html>
      <body>
          <div style="width:100px;height:100px;background-color:#ff0000;"></div>
          <div style="width:200px;height:50px;background-color:#00ff00;"></div>
      </body>
  </html>
  ```
- [ ] ウィンドウに色付きの矩形が表示されることを確認

**成果確認**:
```bash
cargo run
# ウィンドウが開き、色付きの矩形が表示される
```

### タスク4.6: テキストレンダリング（オプション）

- [ ] テキストノードを処理
- [ ] 基本的なフォントレンダリング
  - [ ] `fontdue` や `rusttype` を検討
- [ ] テキストの位置と色を設定
- [ ] ディスプレイリストに追加

---

## フェーズ5: ネットワーク機能

### タスク5.1: URLパーサーの実装

- [ ] `src/network.rs` ファイルを作成
- [ ] `URL` 構造体を定義
  - [ ] `scheme: String` (http, https)
  - [ ] `host: String`
  - [ ] `port: Option<u16>`
  - [ ] `path: String`
- [ ] `parse_url(url: &str) -> Result<URL, Error>` を実装
  - [ ] スキームをパース
  - [ ] ホストをパース
  - [ ] ポートをパース（デフォルト: 80 or 443）
  - [ ] パスをパース
- [ ] テストを作成
  - [ ] `http://example.com/path` をパース
  - [ ] `https://example.com:8080/path?query` をパース

### タスク5.2: HTTPクライアントの実装

- [ ] `Cargo.toml` に依存関係を追加
  ```toml
  [dependencies]
  ureq = "2.9"  # 軽量なHTTPクライアント
  ```
- [ ] `fetch(url: &str) -> Result<String, Error>` を実装
  - [ ] GETリクエストを送信
  - [ ] レスポンスボディを文字列として取得
  - [ ] ステータスコードをチェック
  - [ ] エラーハンドリング
- [ ] テストを作成（実際のHTTPリクエスト）
  - [ ] `http://example.com` を取得
  - [ ] HTMLが返されることを確認

### タスク5.3: リソースローダーの実装

- [ ] `load_page(url: &str) -> Result<(String, Option<String>), Error>` を実装
  - [ ] HTMLを取得
  - [ ] インラインCSSを抽出（`<style>`タグ）
  - [ ] 外部CSSの取得（オプション、`<link>`タグ）
- [ ] `extract_inline_css(html: &str) -> String` を実装
  - [ ] `<style>...</style>` の内容を抽出
- [ ] テストを作成

### タスク5.4: 統合

- [ ] `main.rs` を更新
  - [ ] コマンドライン引数からURLを取得
  - [ ] URLからページをロード
  - [ ] HTML/CSSをパース
  - [ ] レンダリングパイプラインを実行
  - [ ] ウィンドウに表示
- [ ] エラーハンドリング
  - [ ] ネットワークエラー
  - [ ] パースエラー
  - [ ] エラーメッセージを表示

**成果確認**:
```bash
cargo run http://example.com
# example.comのページが表示される
```

### タスク5.5: ローカルファイルのサポート

- [ ] `file://` スキームのサポート
- [ ] ローカルHTMLファイルを読み込む
- [ ] 相対パスのCSS参照を解決
- [ ] テストを作成

---

## フェーズ6: 統合とUI改善

### タスク6.1: 基本的なUI構造

- [ ] `src/browser.rs` ファイルを作成
- [ ] `Browser` 構造体を定義
  - [ ] `current_url: String`
  - [ ] `history: Vec<String>`
  - [ ] `window: Window`
  - [ ] `viewport: Dimensions`
- [ ] `Browser::new() -> Browser` を実装
- [ ] `navigate(&mut self, url: &str) -> Result<(), Error>` を実装
  - [ ] URLをロード
  - [ ] レンダリングパイプラインを実行
  - [ ] 履歴に追加

### タスク6.2: アドレスバーの実装

- [ ] コマンドラインまたは標準入力からURLを取得
- [ ] URLを検証
- [ ] ナビゲーションを実行
- [ ] 現在のURLを表示

**簡易版**:
```rust
println!("Enter URL:");
let mut url = String::new();
io::stdin().read_line(&mut url)?;
browser.navigate(&url.trim())?;
```

### タスク6.3: キーボード操作

- [ ] `minifb` のキーイベントを処理
- [ ] 基本的な操作を実装
  - [ ] `R` キー: リロード
  - [ ] `Q` キー: 終了
  - [ ] `ESC` キー: 終了
  - [ ] 矢印キー: スクロール（オプション）
- [ ] イベントループを更新

### タスク6.4: スクロール機能

- [ ] `scroll_offset: f32` をBrowserに追加
- [ ] 矢印キーでスクロール
  - [ ] 上下にオフセットを変更
  - [ ] レイアウト計算時にオフセットを適用
- [ ] ページの境界をチェック
  - [ ] 0未満にスクロールしない
  - [ ] ページの高さを超えない
- [ ] 再描画

### タスク6.5: ウィンドウリサイズ対応

- [ ] リサイズイベントを検出
- [ ] ビューポートサイズを更新
- [ ] レイアウトを再計算
- [ ] 再描画

### タスク6.6: エラーハンドリング

- [ ] エラー型を定義
  - [ ] `NetworkError`
  - [ ] `ParseError`
  - [ ] `RenderError`
- [ ] エラーページの実装
  - [ ] エラーメッセージを表示
  - [ ] 簡単なHTMLで表示
- [ ] ロギング
  - [ ] 重要なイベントをログ出力
  - [ ] デバッグ情報を表示

### タスク6.7: パフォーマンス測定

- [ ] 各ステージの時間を測定
  - [ ] フェッチ時間
  - [ ] パース時間
  - [ ] レイアウト時間
  - [ ] レンダリング時間
- [ ] 結果をログ出力
- [ ] ボトルネックを特定

### タスク6.8: 最適化

- [ ] 不要な再レイアウトを避ける
- [ ] ディスプレイリストのキャッシング
- [ ] 効率的な文字列処理
- [ ] メモリ使用量の削減
- [ ] プロファイリング
  - [ ] `cargo flamegraph` などを使用

### タスク6.9: ドキュメント作成

- [ ] README.md を更新
  - [ ] プロジェクトの説明
  - [ ] ビルド方法
  - [ ] 使用方法
  - [ ] サポートしている機能
  - [ ] 制限事項
- [ ] コードにドキュメントコメントを追加
- [ ] 各モジュールのREADMEを作成（オプション）

### タスク6.10: 最終テスト

- [ ] 複数のWebページでテスト
  - [ ] `http://example.com`
  - [ ] 簡単な自作HTMLページ
  - [ ] 複雑なレイアウトのページ
- [ ] エッジケースのテスト
  - [ ] 空のページ
  - [ ] 大きなページ
  - [ ] 無効なHTML/CSS
- [ ] クロスプラットフォームテスト
  - [ ] macOS
  - [ ] Linux
  - [ ] Windows

**成果確認**:
```bash
cargo run http://example.com
# 完全に動作する超軽量ブラウザ
# URLからページをロード、レンダリング、操作可能
```

---

## 完成チェックリスト

全フェーズ完了後の最終確認:

- [ ] すべてのフェーズのタスクが完了
- [ ] 単体テストが通る
- [ ] 統合テストが通る
- [ ] 複数のWebページで動作確認
- [ ] ドキュメントが完成
- [ ] コードがきれいで読みやすい
- [ ] README.mdが完成
- [ ] パフォーマンスが許容範囲内
- [ ] メモリリークがない
- [ ] エラーハンドリングが適切
- [ ] Gitにコミットし、タグを付ける（v1.0）

---

## 次のステップ（オプション）

プロジェクトをさらに発展させるアイデア:

- [ ] 画像のサポート（PNG/JPEG）
- [ ] リンクのクリック処理
- [ ] 履歴のナビゲーション（戻る/進む）
- [ ] ブックマーク機能
- [ ] フォームのサポート
- [ ] より高度なCSSプロパティ（flexbox等）
- [ ] JavaScriptの基本的なサポート
- [ ] デベロッパーツール（DOM inspector等）
- [ ] マルチタブのサポート
- [ ] パフォーマンスの大幅な向上

おめでとうございます！超軽量ブラウザが完成しました 🎉
