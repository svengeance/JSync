use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, color, mouse};

#[derive(Clone, Copy)]
pub enum Art {
    Coast,
    Book,
    Prev,
    Next,
    Play,
    Pause,
}

fn poly(f: &mut Frame, p: &[(f32, f32)], c: Color) {
    f.fill(
        &Path::new(|b| {
            b.move_to(Point::new(p[0].0, p[0].1));
            for &(x, y) in &p[1..] {
                b.line_to(Point::new(x, y))
            }
            b.close()
        }),
        c,
    );
}

fn rect(f: &mut Frame, x: f32, y: f32, w: f32, h: f32, c: Color) {
    f.fill_rectangle(Point::new(x, y), Size::new(w, h), c)
}

fn blend(a: Color, b: Color, t: f32) -> Color {
    Color::from_rgb(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
    )
}

// Static illustration. Cache across playback updates, repaint only on resize.
fn coast(f: &mut Frame) {
    let (w, h) = (f.width(), f.height());
    let sun = w * 0.716;
    let horizon = h * 0.66;
    let ink = color!(0x26273e);
    for j in 0..h.ceil() as i32 {
        let y = j as f32;
        let c = if y < horizon {
            blend(color!(0x685e91), color!(0xffaf85), (y / horizon).sqrt())
        } else {
            blend(
                color!(0xaa7584),
                color!(0x443f63),
                (y - horizon) / (h - horizon),
            )
        };
        rect(f, 0., y, w, 1.1, c)
    }
    for (r, a) in [(0.39, 0.08), (0.29, 0.12), (0.204, 1.)] {
        f.fill(
            &Path::circle(Point::new(sun, h * 0.56), h * r),
            Color {
                a,
                ..color!(0xffe5ae)
            },
        );
    }
    for i in 0..25 {
        let x = (i * 113 % 229) as f32 / 229. * w;
        let y = (i * 73 % 29) as f32 / 60. * h + 0.09 * h;
        rect(
            f,
            x,
            y,
            h * (0.1 + (i % 7) as f32 * 0.13),
            1.2,
            Color {
                a: 0.37,
                ..color!(0xffceb5)
            },
        );
    }
    for i in 0..60 {
        let x = sun + ((i * 149 % 83) as f32 / 83. - 0.5) * h * 0.65;
        let y = horizon + (i * 47 % 67) as f32 / 67. * (h - horizon);
        rect(
            f,
            x,
            y,
            (i % 8 + 2) as f32 * 1.6,
            1.3,
            Color {
                a: 0.65,
                ..color!(0xffc79a)
            },
        );
    }
    for (base, scale, c) in [
        (0.675, 0.25, color!(0x885e79)),
        (0.73, 0.20, color!(0x564969)),
        (0.82, 0.18, color!(0x393855)),
    ] {
        let mut points = vec![(0., h * base)];
        for i in 0..=52 {
            let x = i as f32 / 52.;
            let bump = (x * 23. + base * 50.).sin() * 0.25 + (x * 13.).cos() * 0.2;
            let rise = ((x - 0.72).abs() * 5. - 0.1).clamp(0., 1.);
            points.push((
                x * w,
                h * (base - scale * rise * (1. + bump + (i * 17 % 13) as f32 / 70.)),
            ));
        }
        points.push((w, h * base));
        poly(f, &points, c);
    }
    // Bridge, supports, and a short train silhouetted against the water.
    let rail = h * 0.85;
    rect(f, 0., rail, w, 4., ink);
    for i in 0..=(w / 54.) as i32 {
        let x = i as f32 * 54.;
        rect(f, x, rail, 4., h - rail, ink);
        poly(
            f,
            &[(x - 6., rail), (x + 10., rail), (x + 2., rail + 12.)],
            ink,
        );
    }
    let unit = (h * 0.42).clamp(32., 88.);
    for i in 0..3 {
        let x = w * 0.77 + unit * (i as f32 - 1.);
        let y = rail - unit * 0.27;
        rect(f, x, y, unit - 1.5, unit * 0.27, ink);
        rect(f, x + 4., y - 2., unit * 0.4, 2., ink);
        for k in 0..7 {
            rect(
                f,
                x + unit * (0.045 + 0.13 * k as f32),
                y + unit * 0.045,
                unit * 0.097,
                unit * 0.105,
                if k % 3 == 0 {
                    color!(0xe89975)
                } else {
                    color!(0xffce91)
                },
            );
        }
        rect(f, x, y + unit * 0.19, unit - 1.5, 1.2, color!(0xbc6866));
    }
    for i in 0..3 {
        let x = w * 0.95 - i as f32 * unit * 2.45;
        rect(f, x, h * 0.32, 2., h * 0.53, ink);
        rect(f, x - 7., h * 0.39, 14., 2., ink);
        let path = Path::new(|b| {
            b.move_to(Point::new(x, h * 0.39));
            b.quadratic_curve_to(
                Point::new(x - unit * 1.225, h * 0.53),
                Point::new(x - unit * 2.45, h * 0.39),
            )
        });
        f.stroke(&path, Stroke::default().with_color(ink).with_width(0.85));
    }
    let edge = if w < 580. { 0.73 } else { 0.65 };
    for i in 0..(w * edge).ceil() as i32 {
        let t = i as f32 / (w * edge);
        rect(
            f,
            i as f32,
            0.,
            1.,
            h,
            Color {
                a: 0.98 * (1. - t * t),
                ..color!(0x191b29)
            },
        )
    }
}

impl<M> canvas::Program<M> for Art {
    type State = canvas::Cache;
    fn draw(
        &self,
        cache: &Self::State,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry> {
        if matches!(self, Art::Coast) {
            return vec![cache.draw(renderer, bounds.size(), coast)];
        }
        let mut frame = Frame::new(renderer, bounds.size());
        let f = &mut frame;
        let c = color!(0xfba58c);
        let ink = color!(0x191925);
        match self {
            Art::Book => {
                f.fill(&Path::circle(Point::new(13., 6.), 4.6), c);
                poly(f, &[(0., 7.), (11.8, 12.), (11.8, 24.), (0., 19.)], c);
                poly(f, &[(14.2, 12.), (26., 7.), (26., 19.), (14.2, 24.)], c);
            }
            Art::Prev | Art::Next => {
                let light = color!(0xe3e4ef);
                if matches!(self, Art::Next) {
                    poly(f, &[(3., 3.), (15., 10.), (3., 17.)], light);
                    rect(f, 15., 3., 2., 14., light);
                } else {
                    poly(f, &[(17., 3.), (5., 10.), (17., 17.)], light);
                    rect(f, 3., 3., 2., 14., light);
                }
            }
            Art::Play => poly(f, &[(5., 1.), (19., 10.), (5., 19.)], ink),
            Art::Pause => {
                rect(f, 4., 2., 4., 16., ink);
                rect(f, 12., 2., 4., 16., ink);
            }
            Art::Coast => unreachable!(),
        }
        vec![frame.into_geometry()]
    }
}
