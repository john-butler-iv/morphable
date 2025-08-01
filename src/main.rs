mod elements;
mod script;

use eframe::{
    App, NativeOptions,
    egui::{CentralPanel, FontDefinitions, ViewportBuilder, Painter, FontId, Color32, Rect, Pos2, Vec2, Label, Stroke, Align, Align2, Widget, Ui, Response, epaint::RectShape, StrokeKind},
    run_native,
};

trait PresentableComponent { 
    fn draw(&self, painter: &Painter);
}

const HEIGHT: u32 = 1080;
const WIDTH: u32 = 1920;
const FPS: u32 = 60;

struct TextBox {
    pub bounding_box: elements::rectangle::Rectangle,

    pub label: String,
    pub justification: Align,
    pub vertical_alignment: Align,
    pub font: FontId,
    pub text_color: Color32,

    pub padding_left: f32,
    pub padding_right: f32,
    pub padding_top: f32,
    pub padding_bottom: f32,
}

impl PresentableComponent for TextBox {
    fn draw(&self, painter: &Painter) {


        let text_pos_x = match self.justification {
            Align::Min => {
                self.bounding_box.rect.min.x + self.padding_left
            }, Align:: Center => {
                self.bounding_box.rect.min.x + self.bounding_box.rect.width() / 2.0
            }, Align:: Max => {
                self.bounding_box.rect.max.x - self.padding_right
            }
        };
        let text_pos_y = match self.vertical_alignment {
            Align::Min => {
                self.bounding_box.rect.min.y + self.padding_top
            }, Align:: Center => {
                self.bounding_box.rect.min.y + self.bounding_box.rect.height() / 2.0
            }, Align:: Max => {
                self.bounding_box.rect.max.y - self.padding_bottom
            }
        };


        painter.text(Pos2::from([text_pos_x, text_pos_y]), Align2([self.justification, self.vertical_alignment]), self.label.clone(), self.font.clone(), self.text_color);
    }
}

struct Slide {
    bg_color: Color32,
    components: Vec<Box<dyn PresentableComponent>>
}

struct Presentation {
    slides: Vec<Slide>,
    current_frame: usize,
}

impl Presentation {
    pub fn new() -> Self {
        println!("{:?}",&FontDefinitions::default().families);
        let title = TextBox{
            label: String::from("Hello, World!"),
            justification: Align::Min,
            vertical_alignment: Align::Min,
            bounding_box: RectShape::stroke(
                Rect::from_min_max(
                Pos2::from(&[50.0, (HEIGHT/6) as f32]),
                Pos2::from(&[(WIDTH - 200) as f32, (HEIGHT * 5 / 6) as f32]),
            ), 0, Stroke::NONE, StrokeKind::Inside),
            font: FontId::monospace(46.0),
            text_color: Color32::BLACK,
            padding_left: 5.0,
            padding_right: 5.0,
            padding_top: 5.0,
            padding_bottom: 5.0,
        };
        let components = vec![Box::new(title) as Box<dyn PresentableComponent>];
        let slides =vec![Slide{components,}]; 
        Presentation {
            slides,
            current_frame: 0,
        }
    }
}

impl App for Presentation {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        CentralPanel::default().show(ctx, |ui| {
            for component in self.slides[self.current_frame].components.iter() {
                let painter = ui.painter();
                component.draw(painter);
            }
        });
    }
}

fn main() -> eframe::Result {
    let ui_height = 1080.0;
    let ui_width = 1920.0;
    let native_options = NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([ui_width, ui_height])
            //.with_maximized(true) - doesn't seem to work
            ,
            ..Default::default()
    };

    run_native(
        "Viewer",
        native_options,
        Box::new(|_cc| Ok(Box::new(Presentation::new()))),
    )
}
