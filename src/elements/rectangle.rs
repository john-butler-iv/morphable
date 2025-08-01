use eframe::egui::{epaint::RectShape, Rect, Painter, Color32, Stroke, StrokeKind, Vec2};

#[derive(Clone)]
pub struct Rectangle(pub RectShape);

impl Rectangle {
    fn from(rect: Rect) -> Self {
        Rectangle(RectShape::stroke(rect, 0, Stroke::new(1., Color32::BLACK), StrokeKind::Inside))
    }
}

impl super::PresentableComponent for Rectangle {
    fn draw(&self, painter: &Painter) {
        painter.rect(self.0.rect, self.0.corner_radius, self.0.fill, self.0.stroke, self.0.stroke_kind);
    }
}

impl super::Morphable for Rectangle {
    type DifferenceSet = (Vec2, Vec2);

    fn get_difference(&self, other: &Self) -> Self::DifferenceSet {
        (
            other.0.rect.min - self.0.rect.min,
            other.0.rect.max - self.0.rect.max,
        )
    }

    fn scale_difference(diff: &Self::DifferenceSet, scalar: f32) -> Self::DifferenceSet {
        (
            diff.0 * scalar,
            diff.1 * scalar,
        )
    }

    fn apply_difference(mut self, diff: Self::DifferenceSet) -> Self {
        self.0.rect = Rect::from_min_max(
            self.0.rect.min + diff.0,
            self.0.rect.max + diff.1
        );
        self
    }
}


