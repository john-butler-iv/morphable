use eframe::egui::{Painter, Pos2, Rect, epaint::PathStroke, Vec2};


#[derive(Clone)]
pub enum CapType {
    Flat,
    Rounded,
    //Circle(super::ellipse::Ellipse)
}

#[derive(Clone)]
struct LinePoint {
    pos: Pos2,
    cap: CapType,
}

#[derive(Clone)]
pub struct Line {
    points: [LinePoint; 2],
    stroke: PathStroke,
}

impl super::PresentableComponent for Line {
    fn draw(&self, painter: &Painter) {
        painter.line(vec![self.points[0].pos, self.points[1].pos], self.stroke.clone());
    }
}

impl super::Morphable for Line {
    type DifferenceSet = (Vec2, Vec2);

    fn get_difference(&self, other: &Self) -> Self::DifferenceSet {
        (
            other.points[0].pos - self.points[0].pos,
            other.points[1].pos - self.points[1].pos,
         )
    }

    fn scale_difference(diff: &Self::DifferenceSet, scalar: f32) -> Self::DifferenceSet {
        (
            diff.0 * scalar,
            diff.1 * scalar
        )
    }

    fn apply_difference(mut self, diff: Self::DifferenceSet) -> Self {
        self.points[0].pos += diff.0;
        self.points[1].pos += diff.1;
        self
    }
}
