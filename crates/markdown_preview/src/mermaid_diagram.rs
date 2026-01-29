use gpui::{div, img, px, App, ElementId, IntoElement, ParentElement, SharedString, Styled, Window};
use theme::ActiveTheme;
use ui::prelude::*;

#[derive(IntoElement)]
pub struct MermaidDiagram {
    id: ElementId,
    source: SharedString,
}

impl MermaidDiagram {
    pub fn new(id: impl Into<ElementId>, source: SharedString) -> Self {
        Self {
            id: id.into(),
            source,
        }
    }
}

impl gpui::RenderOnce for MermaidDiagram {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_dark = cx.theme().appearance == theme::Appearance::Dark;

        // Render synchronously (mermaid-rs-renderer is fast: 2-6ms)
        let render_result = render_mermaid_to_svg(&self.source, is_dark);

        let background_color = cx.theme().colors().surface_background;
        let border_color = cx.theme().colors().border;
        let text_muted = cx.theme().colors().text_muted;

        div()
            .id(self.id)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .w_full()
            .min_h(px(200.0))
            .bg(background_color)
            .border_1()
            .border_color(border_color)
            .rounded_md()
            .p_4()
            .child(match render_result {
                Ok(svg_string) => {
                    // Render SVG to image
                    let svg_renderer = cx.svg_renderer();
                    match svg_renderer.render_single_frame(svg_string.as_bytes(), 1.0, true) {
                        Ok(render_image) => {
                            // Successfully rendered - show the diagram
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .w_full()
                                .child(
                                    img(gpui::ImageSource::Render(render_image.into()))
                                        .max_w_full()
                                        .object_fit(gpui::ObjectFit::Contain),
                                )
                                .into_any_element()
                        }
                        Err(e) => {
                            // SVG rendering error
                            render_error(
                                &format!("SVG render error: {}", e),
                                text_muted,
                            )
                        }
                    }
                }
                Err(error_msg) => {
                    // Mermaid parsing/rendering error
                    render_error(&error_msg, text_muted)
                }
            })
    }
}

fn render_error(error_msg: &str, text_muted: gpui::Hsla) -> gpui::AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            h_flex()
                .gap_2()
                .child(Icon::new(IconName::XCircle).color(Color::Error))
                .child(Label::new("Failed to render diagram").color(Color::Error)),
        )
        .child(div().text_color(text_muted).child(error_msg.to_string()))
        .into_any_element()
}

/// Renders a mermaid diagram to SVG string
fn render_mermaid_to_svg(source: &str, _is_dark: bool) -> Result<String, String> {
    // Catch panics from the renderer library (e.g., dagre_rust unwrap failures)
    let result = std::panic::catch_unwind(|| mermaid_rs_renderer::render(source));

    match result {
        Ok(Ok(svg)) => Ok(svg),
        Ok(Err(e)) => Err(format!("Mermaid error: {}", e)),
        Err(_) => Err("Unable to render this diagram. It may use unsupported features.".to_string()),
    }
}

/// Helper function to create a mermaid diagram element
pub fn mermaid_diagram(id: impl Into<ElementId>, source: SharedString) -> MermaidDiagram {
    MermaidDiagram::new(id, source)
}
