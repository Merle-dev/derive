use std::rc::Rc;

use lsp_types::{SemanticToken, SemanticTokenType};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use crate::{Context, components::buffer::TextBuffer};

impl TextBuffer {
    pub fn render_internal(&self, area: Rect, buffer: &mut Buffer, ctx: &mut Context) {
        match ctx
            .editor
            .buffers
            .get(&self.id)
            .map(|doc| doc.semantic_tokens.as_ref())
            .flatten()
        {
            Some(semantic_tokens) => {
                self.render_with_semantic_tokens(area, buffer, ctx, semantic_tokens.clone())
            }
            None => self.render_without_semantic_tokens(area, buffer, ctx, Color::White),
        }
    }

    fn render_with_semantic_tokens(
        &self,
        area: Rect,
        buffer: &mut Buffer,
        ctx: &mut Context,
        semantic_tokens: Rc<Vec<SemanticToken>>,
    ) {
        let mut semantic_token_index = 0usize;
        let mut semantic_token_length = 0usize;

        let max_line_num = (area.height as usize + self.scroll.y + 1).ilog10() as usize;
        let rope = self.get_rope(ctx).unwrap();

        for (index, line) in (0..area.height as usize)
            .map(|i| rope.get_line(i + self.scroll.y))
            .enumerate()
        {
            let area = Rect {
                y: area.y + index as u16,
                height: 1,
                ..area
            };
            let line_num = index + self.scroll.y + 1;
            let line_num_spacing = " ".repeat(max_line_num - line_num.ilog10() as usize);
            if let Some(line) = line {
                let line = line.to_string();
                let mut spans = vec![Span::raw(format!(" {line_num_spacing}{line_num}   ",))];
                for (word, color) in
                    prepare_string(line, &mut semantic_token_index, &semantic_tokens)
                {
                    spans.push(Span::styled(word, Style::new().fg(color)));
                }
                Paragraph::new(Line::from(spans)).render(area, buffer);
            }
        }
        self.update_last_pos(Rect {
            x: area.x + max_line_num as u16 + 5,
            ..area
        });
        self.update_app_cursor(ctx);
    }

    fn render_without_semantic_tokens(
        &self,
        area: Rect,
        buffer: &mut Buffer,
        ctx: &mut Context,
        color: Color,
    ) {
        let max_line_num = (area.height as usize + self.scroll.y + 1).ilog10() as usize;
        let rope = self.get_rope(ctx).unwrap();

        for (index, line) in (0..area.height as usize)
            .map(|i| rope.get_line(i + self.scroll.y))
            .enumerate()
        {
            let area = Rect {
                y: area.y + index as u16,
                height: 1,
                ..area
            };
            let line_num = index + self.scroll.y + 1;
            let line_num_spacing = " ".repeat(max_line_num - line_num.ilog10() as usize);
            if let Some(line) = line {
                Paragraph::new(format!(
                    " {line_num_spacing}{line_num}   {}",
                    line.to_string()
                ))
                .fg(color)
                .render(area, buffer);
            }
        }
        self.update_last_pos(Rect {
            x: area.x + max_line_num as u16 + 5,
            ..area
        });
        self.update_app_cursor(ctx);
    }
}

fn prepare_string(
    mut line: String,
    index: &mut usize,
    semantic_tokens: &Rc<Vec<SemanticToken>>,
) -> Vec<(String, Color)> {
    let mut buf = vec![];
    while !line.is_empty() {
        let semantic_token = semantic_tokens[*index];
        let color = match_token_to_color(u32_to_token(semantic_token.token_type));
        let (head, tail) = line.split_at(semantic_token.length as usize);
        buf.push((head.to_string(), color));
        line = tail.to_string();
        *index += 1;
    }
    buf
}

fn match_token_to_color(token: SemanticTokenType) -> Color {
    match token.as_str() {
        // Comments & Literals
        "comment" => Color::DarkGray,
        "string" => Color::Green,
        "regexp" => Color::LightGreen,
        "number" => Color::LightYellow,

        // Keywords, Modifiers & Operators
        "keyword" => Color::Magenta,
        "modifier" => Color::LightMagenta,
        "operator" => Color::LightRed,
        "macro" => Color::Red,
        "decorator" => Color::Red,

        // Types & Definitions
        "namespace" => Color::LightBlue,
        "type" => Color::Yellow,
        "class" => Color::Yellow,
        "struct" => Color::Yellow,
        "interface" => Color::LightYellow,
        "enum" => Color::Yellow,
        "typeParameter" => Color::LightYellow,

        // Functions & Methods
        "function" => Color::Blue,
        "method" => Color::LightBlue,

        // Variables, Properties & Values
        "variable" => Color::White,
        "parameter" => Color::Gray,
        "property" => Color::Cyan,
        "enumMember" => Color::LightCyan,
        "event" => Color::LightCyan,

        // Fallback
        _ => Color::Reset,
    }
}

fn u32_to_token(token_idx: u32) -> SemanticTokenType {
    match token_idx {
        0 => SemanticTokenType::NAMESPACE,
        1 => SemanticTokenType::TYPE,
        2 => SemanticTokenType::CLASS,
        3 => SemanticTokenType::ENUM,
        4 => SemanticTokenType::INTERFACE,
        5 => SemanticTokenType::STRUCT,
        6 => SemanticTokenType::TYPE_PARAMETER,
        7 => SemanticTokenType::PARAMETER,
        8 => SemanticTokenType::VARIABLE,
        9 => SemanticTokenType::PROPERTY,
        10 => SemanticTokenType::ENUM_MEMBER,
        11 => SemanticTokenType::EVENT,
        12 => SemanticTokenType::FUNCTION,
        13 => SemanticTokenType::METHOD,
        14 => SemanticTokenType::MACRO,
        15 => SemanticTokenType::KEYWORD,
        16 => SemanticTokenType::MODIFIER,
        17 => SemanticTokenType::COMMENT,
        18 => SemanticTokenType::STRING,
        19 => SemanticTokenType::NUMBER,
        20 => SemanticTokenType::REGEXP,
        21 => SemanticTokenType::OPERATOR,
        _ => SemanticTokenType::DECORATOR,
    }
}
