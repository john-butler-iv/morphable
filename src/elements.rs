pub mod rectangle;
pub mod line;
pub mod text_box;

use eframe::egui::Painter;


pub trait PresentableComponent {
    fn draw(&self, painter: &Painter);
}

pub trait Morphable: PresentableComponent + Clone {
    type DifferenceSet;

    fn get_difference(&self, other: &Self) -> Self::DifferenceSet;

    fn scale_difference(diff: &Self::DifferenceSet, scalar: f32) -> Self::DifferenceSet;

    fn apply_difference(self, diff: Self::DifferenceSet) -> Self; 

    fn animate_to(self, final_state: Self) -> Animation<Self> {
        self.animate_to_with(final_state, super::FPS as u16 / 2, Animation::<Self>::ease())
    }
    fn animate_to_with(self, final_state: Self, total_frames: u16, easing_fn: EasingFn) -> Animation<Self>{
        let differences = self.get_difference(&final_state);
        Animation {
            base_component: self,
            difference_set: differences,
            final_component: final_state,

            current_frame: 0,
            duration: total_frames,
            easing_fn,

        }
    }
}

pub struct Animation<T: Morphable> {
    base_component: T,
    difference_set: <T as Morphable>::DifferenceSet,
    final_component: T,

    current_frame: u16,
    duration: u16,
    easing_fn: EasingFn,
}

type EasingFn = Box<dyn Fn(u16, u16) -> f32>;
impl<T: Morphable> Animation<T> {

    fn linear() -> EasingFn {
        Box::new(|current_frame: u16, duration: u16|
            (current_frame as f32) / (duration as f32)
        )
    }
    fn cubic_bezier(a: f32, b: f32, c:f32 , d: f32) -> EasingFn {
        assert!(0.0 <= a && a <= 1.0);
        assert!(0.0 <= c && c <= 1.0);
        Box::new(move |current_frame: u16, duration: u16|{
            let t = Self::linear()(current_frame, duration);
            let inv_t = 1.0 - t;

            a * inv_t.powf(3.0)
                + b * 3.0 * inv_t.powf(2.0) * inv_t
                + c * 3.0 * inv_t * t.powf(2.0)
                + d * t.powf(3.0)
        })
    }
    fn ease() -> EasingFn {
        Self::cubic_bezier(0.25, 0.1, 0.25, 1.0)
    }
    fn ease_in() -> EasingFn {
        Self::cubic_bezier(0.42, 0.0, 1.0, 1.0)
    }
    fn ease_out() -> EasingFn {
        Self::cubic_bezier(0.0, 0.0, 0.58, 1.0)
    }
    fn ease_in_out() -> EasingFn {
        Self::cubic_bezier(0.42, 0.0, 0.58, 1.0)
    }

    fn advance_frame(&mut self) -> T {
        if !self.is_done() {
            self.current_frame += 1;
        }
        self.get_current_component()
    }

    fn get_current_component(&self) -> T{
        let progress = (self.easing_fn)(self.current_frame, self.duration);

        let scaled_diff = T::scale_difference(&self.difference_set, progress);
        self.base_component.clone().apply_difference(scaled_diff)
    }

    fn into_final(self) -> T {
        self.final_component
    }

    fn is_done(&self) -> bool {
        self.current_frame == self.duration
    }

}

