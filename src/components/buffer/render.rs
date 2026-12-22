use std::{rc::Rc, sync::Arc};

use lsp_types::{SemanticToken, SemanticTokenType};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use crate::{Context, components::buffer::TextBuffer, config::Config, editor::Cursor};

impl TextBuffer {
    pub fn render_internal(&self, area: Rect, buffer: &mut Buffer, ctx: &mut Context) {
        match ctx
            .buffers
            .0
            .get(&self.file)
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
        let config = &ctx.config.clone();

        let max_line_num = (area.height as usize + self.scroll.y + 1).ilog10() as usize;
        let rope = self.get_rope(ctx).unwrap();

        let mut token_iter = semantic_tokens.iter().peekable();
        let mut current_line_idx = 0usize;
        let mut last_token_start = 0usize;

        for (index, line) in (0..area.height as usize)
            .map(|i| rope.get_line(i + self.scroll.y))
            .enumerate()
        {
            let target_line = index + self.scroll.y;
            let line_area = Rect {
                y: area.y + index as u16,
                height: 1,
                ..area
            };
            let line_num = target_line + 1;
            let pad = max_line_num.saturating_sub(line_num.ilog10() as usize);
            let mut spans = vec![Span::raw(format!(" {}{}   ", " ".repeat(pad), line_num))];

            let line_str = line.map(|l| l.to_string()).unwrap_or_default();
            let mut cursor = 0usize;

            while let Some(tok) = token_iter.peek() {
                let delta_line = tok.delta_line as usize;
                let next_line = current_line_idx + delta_line;

                if next_line > target_line {
                    break;
                }

                let tok = token_iter.next().unwrap();
                current_line_idx = next_line;
                last_token_start = if delta_line > 0 {
                    tok.delta_start as usize
                } else {
                    last_token_start + tok.delta_start as usize
                };

                // Only build spans for lines actually visible in the viewport
                if current_line_idx < target_line || line_str.is_empty() {
                    continue;
                }

                let tok_start = last_token_start;
                let tok_end = tok_start.saturating_add(tok.length as usize);

                if tok_start > cursor {
                    if let Some(gap) = line_str.get(cursor..tok_start.min(line_str.len())) {
                        spans.push(Span::raw(gap.to_string()));
                    }
                }

                if let Some(text) =
                    line_str.get(tok_start.min(line_str.len())..tok_end.min(line_str.len()))
                {
                    let style =
                        Style::new().fg(match_token_to_color(u32_to_token(tok.token_type), config));
                    spans.push(Span::styled(text.to_string(), style));
                    cursor = cursor.max(tok_end.min(line_str.len()));
                }
            }

            if cursor < line_str.len() {
                if let Some(tail) = line_str.get(cursor..) {
                    spans.push(Span::raw(tail.to_string()));
                }
            }

            Paragraph::new(Line::from(spans)).render(line_area, buffer);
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

    pub(crate) fn render_menu(&self, area: Rect, buffer: &mut Buffer, ctx: &mut Context) {
        if let Some((menu_info, menu_area, position)) = ctx
            .buffers
            .0
            .get(&self.file)
            .and_then(|doc| doc.menu_information.clone())
        {
            if let Some(last_rect) = self.last_rect.get() {
                let y = if self.show_cursor.y < area.height / 2 {
                    menu_area.y + last_rect.y + position.y.saturating_sub(self.scroll.y) as u16 + 1
                } else {
                    (menu_area.y + last_rect.y)
                        + (position.y.saturating_sub(self.scroll.y) as u16)
                            .saturating_sub(menu_area.height + 2)
                };
                self.render_menu_internal(
                    Rect {
                        x: menu_area.x + last_rect.x + position.x as u16,
                        y,
                        ..menu_area
                    },
                    buffer,
                    menu_info,
                );
            }
        }
    }

    pub(crate) fn render_selection(&self, _: Rect, buffer: &mut Buffer, ctx: &mut Context) {
        if let Some(Cursor {
            position,
            scroll,
            rect,
        }) = ctx.editor.selection
        {
            let (a, b) = self.min_max_selection(position);

            let rope = self.get_rope(ctx).unwrap();

            for li in a.y..=b.y {
                let ll = rope.line((li as usize).saturating_sub(scroll)).len_chars() as u16;
                let sx = if li == a.y { a.x } else { 0 };
                let ex = if li == b.y { b.x } else { ll };
                let a = Rect {
                    x: sx + rect.x,
                    y: li + rect.y,
                    width: ex - sx,
                    height: 1,
                };
                buffer.set_style(a, Style::new().bg(Color::DarkGray));
            }
        }
    }
}

fn match_token_to_color(token: SemanticTokenType, config: &Arc<Config>) -> Color {
    match token.as_str() {
        // Comments & Literals
        "comment" => config.theme.comment,
        "string" => config.theme.string,
        "regexp" => config.theme.regexp,
        "number" => config.theme.number,

        // Keywords, Modifiers & Operators
        "keyword" => config.theme.keyword,
        "modifier" => config.theme.modifier,
        "operator" => config.theme.operator,
        "macro" => config.theme.r#macro,
        "decorator" => config.theme.decorator,

        // Types & Definitions
        "namespace" => config.theme.namespace,
        "type" => config.theme.r#type,
        "class" => config.theme.class,
        "struct" => config.theme.r#struct,
        "interface" => config.theme.interface,
        "enum" => config.theme.r#enum,
        "typeParameter" => config.theme.type_prameter,

        // Functions & Methods
        "function" => config.theme.function,
        "method" => config.theme.method,

        // Variables, Properties & Values
        "variable" => config.theme.variable,
        "parameter" => config.theme.parameter,
        "property" => config.theme.property,
        "enumMember" => config.theme.enum_member,
        "event" => config.theme.event,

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
