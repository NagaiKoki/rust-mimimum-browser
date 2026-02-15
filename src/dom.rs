use std::collections::HashMap;

/// DOMノードの種類を表すenum
#[derive(Debug, Clone, PartialEq)]
pub enum NodeType {
    /// テキストノード
    Text(String),
    /// 要素ノード
    Element(ElementData),
}

/// HTML要素のデータ（タグ名と属性）
#[derive(Debug, Clone, PartialEq)]
pub struct ElementData {
    pub tag_name: String,
    pub attributes: HashMap<String, String>,
}

/// DOMツリーのノード
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub node_type: NodeType,
    pub children: Vec<Node>,
}

// ===== ヘルパー関数 =====

/// テキストノードを作成
pub fn text(data: String) -> Node {
    Node {
        node_type: NodeType::Text(data),
        children: Vec::new(),
    }
}

/// 要素ノードを作成
pub fn elem(name: String, attrs: HashMap<String, String>, children: Vec<Node>) -> Node {
    Node {
        node_type: NodeType::Element(ElementData {
            tag_name: name,
            attributes: attrs,
        }),
        children,
    }
}

// ===== HTMLパーサー =====

/// HTMLパーサー構造体
pub struct Parser {
    pos: usize,
    input: String,
}

impl Parser {
    /// 現在の文字を返す（消費しない）
    fn next_char(&self) -> char {
        self.input[self.pos..].chars().next().unwrap_or('\0')
    }

    /// 指定した文字列で始まるかチェック
    fn starts_with(&self, s: &str) -> bool {
        self.input[self.pos..].starts_with(s)
    }

    /// 入力の終わりに到達したかチェック
    fn eof(&self) -> bool {
        self.pos >= self.input.len()
    }

    /// 現在の文字を消費して返す
    fn consume_char(&mut self) -> char {
        let mut iter = self.input[self.pos..].char_indices();
        let (_, cur_char) = iter.next().unwrap();
        let (next_pos, _) = iter.next().unwrap_or((1, ' '));
        self.pos += next_pos;
        cur_char
    }

    /// 条件を満たす間、文字を消費して返す
    fn consume_while<F>(&mut self, test: F) -> String
    where
        F: Fn(char) -> bool,
    {
        let mut result = String::new();
        while !self.eof() && test(self.next_char()) {
            result.push(self.consume_char());
        }
        result
    }

    /// 空白文字を消費
    fn consume_whitespace(&mut self) {
        self.consume_while(char::is_whitespace);
    }

    /// タグ名または属性名をパース
    fn parse_tag_name(&mut self) -> String {
        self.consume_while(|c| c.is_alphanumeric() || c == '-').to_lowercase()
    }

    /// 単一の属性をパース（例: class="box"）
    fn parse_attr(&mut self) -> (String, String) {
        let name = self.parse_tag_name();
        assert_eq!(self.consume_char(), '=');
        let value = self.parse_attr_value();
        (name, value)
    }

    /// 引用符で囲まれた属性値をパース
    fn parse_attr_value(&mut self) -> String {
        let open_quote = self.consume_char();
        assert!(open_quote == '"' || open_quote == '\'');
        let value = self.consume_while(|c| c != open_quote);
        assert_eq!(self.consume_char(), open_quote);
        value
    }

    /// 複数の属性をパース
    fn parse_attributes(&mut self) -> HashMap<String, String> {
        let mut attributes = HashMap::new();
        loop {
            self.consume_whitespace();
            if self.next_char() == '>' || self.starts_with("/>") {
                break;
            }
            let (name, value) = self.parse_attr();
            attributes.insert(name, value);
        }
        attributes
    }

    /// テキストノードをパース
    fn parse_text(&mut self) -> Node {
        text(self.consume_while(|c| c != '<'))
    }

    /// 要素ノードをパース
    fn parse_element(&mut self) -> Node {
        // 開始タグ
        assert_eq!(self.consume_char(), '<');
        let tag_name = self.parse_tag_name();
        let attrs = self.parse_attributes();

        // 自己閉じタグのチェック
        if self.starts_with("/>") {
            self.consume_char(); // '/'
            self.consume_char(); // '>'
            return elem(tag_name, attrs, Vec::new());
        }

        assert_eq!(self.consume_char(), '>');

        // 子要素
        let children = self.parse_nodes();

        // 閉じタグ
        assert_eq!(self.consume_char(), '<');
        assert_eq!(self.consume_char(), '/');
        assert_eq!(self.parse_tag_name(), tag_name);
        assert_eq!(self.consume_char(), '>');

        elem(tag_name, attrs, children)
    }

    /// 単一のノードをパース
    fn parse_node(&mut self) -> Node {
        if self.next_char() == '<' {
            self.parse_element()
        } else {
            self.parse_text()
        }
    }

    /// 兄弟ノードのシーケンスをパース
    fn parse_nodes(&mut self) -> Vec<Node> {
        let mut nodes = Vec::new();
        loop {
            self.consume_whitespace();
            if self.eof() || self.starts_with("</") {
                break;
            }
            nodes.push(self.parse_node());
        }
        nodes
    }
}

/// HTMLをパースしてDOMツリーを構築
pub fn parse(source: String) -> Node {
    let mut parser = Parser {
        pos: 0,
        input: source,
    };
    let mut nodes = parser.parse_nodes();

    // ルートノードが1つの場合はそれを返す
    // 複数の場合は、仮想的なルート要素でラップ
    if nodes.len() == 1 {
        nodes.remove(0)
    } else {
        elem("html".to_string(), HashMap::new(), nodes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_node() {
        let node = text("Hello".to_string());
        assert_eq!(node.node_type, NodeType::Text("Hello".to_string()));
        assert_eq!(node.children.len(), 0);
    }

    #[test]
    fn test_element_node() {
        let mut attrs = HashMap::new();
        attrs.insert("class".to_string(), "box".to_string());
        let node = elem("div".to_string(), attrs.clone(), Vec::new());

        match &node.node_type {
            NodeType::Element(elem_data) => {
                assert_eq!(elem_data.tag_name, "div");
                assert_eq!(elem_data.attributes, attrs);
            }
            _ => panic!("Expected Element node"),
        }
    }

    #[test]
    fn test_parse_simple_text() {
        let dom = parse("Hello, World!".to_string());
        assert_eq!(dom.node_type, NodeType::Text("Hello, World!".to_string()));
    }

    #[test]
    fn test_parse_simple_element() {
        let dom = parse("<div></div>".to_string());
        match &dom.node_type {
            NodeType::Element(elem_data) => {
                assert_eq!(elem_data.tag_name, "div");
            }
            _ => panic!("Expected Element node"),
        }
    }

    #[test]
    fn test_parse_element_with_text() {
        let dom = parse("<p>Hello</p>".to_string());
        match &dom.node_type {
            NodeType::Element(elem_data) => {
                assert_eq!(elem_data.tag_name, "p");
                assert_eq!(dom.children.len(), 1);
                assert_eq!(dom.children[0].node_type, NodeType::Text("Hello".to_string()));
            }
            _ => panic!("Expected Element node"),
        }
    }

    #[test]
    fn test_parse_nested_elements() {
        let html = "<html><body><h1>Title</h1><p>Text</p></body></html>".to_string();
        let dom = parse(html);

        match &dom.node_type {
            NodeType::Element(elem_data) => {
                assert_eq!(elem_data.tag_name, "html");
                assert_eq!(dom.children.len(), 1);

                let body = &dom.children[0];
                match &body.node_type {
                    NodeType::Element(body_data) => {
                        assert_eq!(body_data.tag_name, "body");
                        assert_eq!(body.children.len(), 2);
                    }
                    _ => panic!("Expected body element"),
                }
            }
            _ => panic!("Expected html element"),
        }
    }

    #[test]
    fn test_parse_attributes() {
        let html = r#"<div class="box" id="main"></div>"#.to_string();
        let dom = parse(html);

        match &dom.node_type {
            NodeType::Element(elem_data) => {
                assert_eq!(elem_data.tag_name, "div");
                assert_eq!(elem_data.attributes.get("class"), Some(&"box".to_string()));
                assert_eq!(elem_data.attributes.get("id"), Some(&"main".to_string()));
            }
            _ => panic!("Expected Element node"),
        }
    }

    #[test]
    fn test_parse_self_closing() {
        let html = "<img src=\"test.png\" />".to_string();
        let dom = parse(html);

        match &dom.node_type {
            NodeType::Element(elem_data) => {
                assert_eq!(elem_data.tag_name, "img");
                assert_eq!(elem_data.attributes.get("src"), Some(&"test.png".to_string()));
                assert_eq!(dom.children.len(), 0);
            }
            _ => panic!("Expected Element node"),
        }
    }
}
