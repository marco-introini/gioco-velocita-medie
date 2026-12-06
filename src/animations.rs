use crate::quiz::Topic;
use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Stroke, Ui, pos2, vec2};
use std::f32::consts::TAU;

const TEXT: Color32 = Color32::from_rgb(42, 36, 58);
const MUTED: Color32 = Color32::from_rgb(105, 96, 124);
const PURPLE: Color32 = Color32::from_rgb(111, 75, 194);
const PURPLE_LIGHT: Color32 = Color32::from_rgb(218, 204, 242);
const CANVAS: Color32 = Color32::from_rgb(250, 248, 253);
const TRACK: Color32 = Color32::from_rgb(207, 199, 220);
const GREEN: Color32 = Color32::from_rgb(35, 126, 84);
const RED: Color32 = Color32::from_rgb(181, 61, 70);

pub const fn caption(topic: Topic) -> &'static str {
    match topic {
        Topic::Speed => "Osserva quanto spazio viene percorso in ogni secondo.",
        Topic::Acceleration => "Le frecce mostrano la velocità che aumenta a intervalli regolari.",
        Topic::Motion => "Andata e ritorno: confronta spazio percorso e spostamento.",
        Topic::UniformRectilinear => "Il punto si muove lungo una retta nel grafico spazio-tempo.",
        Topic::UniformlyAccelerated => {
            "Partendo da fermo, a tempi uguali corrispondono spazi sempre maggiori."
        }
        Topic::Circular => {
            "La freccia verde è la velocità; quella rossa è l'accelerazione centripeta."
        }
    }
}

pub fn show(ui: &mut Ui, topic: Topic) {
    let desired_size = vec2(ui.available_width(), 210.0);
    let (rect, _) = ui.allocate_exact_size(desired_size, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }

    let painter = ui.painter();
    painter.rect_filled(rect, 12.0, CANVAS);
    let area = rect.shrink(14.0);
    let time = ui.input(|input| input.time);

    match topic {
        Topic::Speed => speed(painter, area, time),
        Topic::Acceleration => acceleration(painter, area, time),
        Topic::Motion => motion(painter, area, time),
        Topic::UniformRectilinear => uniform_rectilinear(painter, area, time),
        Topic::UniformlyAccelerated => uniformly_accelerated(painter, area, time),
        Topic::Circular => circular(painter, area, time),
    }

    // Continua l'animazione solo mentre la scheda è visibile.
    ui.request_repaint();
}

fn loop_phase(time: f64, duration: f64) -> f32 {
    // L'ultimo 10% del ciclo mantiene fermo il risultato prima di ricominciare.
    ((time / duration).fract() as f32 * 1.1).min(1.0)
}

fn text(
    painter: &Painter,
    position: Pos2,
    anchor: Align2,
    value: impl ToString,
    size: f32,
    color: Color32,
) {
    painter.text(position, anchor, value, FontId::proportional(size), color);
}

fn line(painter: &Painter, start: Pos2, end: Pos2, color: Color32, width: f32) {
    painter.line_segment([start, end], Stroke::new(width, color));
}

fn arrow(painter: &Painter, start: Pos2, end: Pos2, color: Color32, width: f32) {
    let delta = end - start;
    if delta.length_sq() < 1.0 {
        return;
    }

    line(painter, start, end, color, width);
    let direction = delta.normalized();
    let perpendicular = vec2(-direction.y, direction.x);
    let head_length = 9.0;
    let head_width = 5.0;
    let base = end - direction * head_length;
    line(
        painter,
        end,
        base + perpendicular * head_width,
        color,
        width,
    );
    line(
        painter,
        end,
        base - perpendicular * head_width,
        color,
        width,
    );
}

fn speed(painter: &Painter, area: Rect, time: f64) {
    let phase = loop_phase(time, 5.0);
    let left = area.left() + 35.0;
    let right = area.right() - 35.0;
    let track_y = area.top() + 100.0;
    let x = left + (right - left) * phase;

    text(
        painter,
        pos2(area.center().x, area.top() + 12.0),
        Align2::CENTER_CENTER,
        "Il punto percorre 5 metri ogni secondo",
        16.0,
        TEXT,
    );
    line(
        painter,
        pos2(left, track_y),
        pos2(right, track_y),
        TRACK,
        4.0,
    );
    line(painter, pos2(left, track_y), pos2(x, track_y), PURPLE, 4.0);

    for tick in 0..=4 {
        let tick_x = left + (right - left) * tick as f32 / 4.0;
        line(
            painter,
            pos2(tick_x, track_y - 7.0),
            pos2(tick_x, track_y + 7.0),
            MUTED,
            1.5,
        );
        text(
            painter,
            pos2(tick_x, track_y - 20.0),
            Align2::CENTER_CENTER,
            format!("{} m", tick * 5),
            12.0,
            MUTED,
        );
        text(
            painter,
            pos2(tick_x, track_y + 22.0),
            Align2::CENTER_CENTER,
            format!("{tick} s"),
            12.0,
            MUTED,
        );
    }

    painter.circle_filled(pos2(x, track_y), 11.0, PURPLE);
    painter.circle_filled(pos2(x, track_y), 4.0, Color32::WHITE);
    text(
        painter,
        pos2(area.center().x, area.bottom() - 5.0),
        Align2::CENTER_CENTER,
        "v = Δs / Δt = 5 m/s",
        18.0,
        PURPLE,
    );
}

fn acceleration(painter: &Painter, area: Rect, time: f64) {
    let phase = loop_phase(time, 4.8);
    let active_row = ((phase * 4.0) as usize).min(3);
    let label_x = area.left() + 8.0;
    let arrow_x = area.left() + 80.0;

    text(
        painter,
        pos2(area.center().x, area.top() + 10.0),
        Align2::CENTER_CENTER,
        "Accelerazione costante: a = 2 m/s²",
        16.0,
        TEXT,
    );

    for row in 0..4 {
        let y = area.top() + 47.0 + row as f32 * 31.0;
        let velocity = row * 2;
        let color = if row == active_row {
            PURPLE
        } else {
            PURPLE_LIGHT
        };
        text(
            painter,
            pos2(label_x, y),
            Align2::LEFT_CENTER,
            format!("t = {row} s"),
            13.0,
            MUTED,
        );

        if velocity == 0 {
            painter.circle_filled(pos2(arrow_x, y), 5.0, color);
        } else {
            let length = 25.0 + velocity as f32 * 17.0;
            arrow(
                painter,
                pos2(arrow_x, y),
                pos2(arrow_x + length, y),
                color,
                3.0,
            );
        }
        text(
            painter,
            pos2(area.right() - 5.0, y),
            Align2::RIGHT_CENTER,
            format!("v = {velocity} m/s"),
            13.0,
            if row == active_row { TEXT } else { MUTED },
        );
    }

    text(
        painter,
        pos2(area.center().x, area.bottom() - 4.0),
        Align2::CENTER_CENTER,
        "Ogni secondo la velocità aumenta di 2 m/s",
        15.0,
        PURPLE,
    );
}

fn motion(painter: &Painter, area: Rect, time: f64) {
    let phase = (time / 6.0).fract() as f32;
    let left = area.left() + 35.0;
    let right = area.right() - 35.0;
    let finish = left + (right - left) * 0.7;
    let track_y = area.top() + 100.0;

    let (position_ratio, distance, displacement) = if phase < 0.55 {
        let progress = phase / 0.55;
        (progress, 100.0 * progress, 100.0 * progress)
    } else {
        let progress = (phase - 0.55) / 0.45;
        (
            1.0 - 0.3 * progress,
            100.0 + 30.0 * progress,
            100.0 - 30.0 * progress,
        )
    };
    let x = left + (right - left) * position_ratio;

    text(
        painter,
        pos2(area.center().x, area.top() + 12.0),
        Align2::CENTER_CENTER,
        "100 m avanti, poi 30 m indietro",
        16.0,
        TEXT,
    );
    line(
        painter,
        pos2(left, track_y),
        pos2(right, track_y),
        TRACK,
        5.0,
    );
    line(
        painter,
        pos2(left, track_y),
        pos2(right, track_y),
        PURPLE_LIGHT,
        3.0,
    );
    for (x, color) in [(left, MUTED), (right, MUTED), (finish, GREEN)] {
        line(
            painter,
            pos2(x, track_y - 8.0),
            pos2(x, track_y + 8.0),
            color,
            2.0,
        );
    }
    text(
        painter,
        pos2(left, track_y + 23.0),
        Align2::CENTER_CENTER,
        "partenza",
        12.0,
        MUTED,
    );
    text(
        painter,
        pos2(right, track_y + 23.0),
        Align2::CENTER_CENTER,
        "inversione",
        12.0,
        MUTED,
    );
    text(
        painter,
        pos2(finish, track_y + 42.0),
        Align2::CENTER_CENTER,
        "arrivo",
        12.0,
        GREEN,
    );

    arrow(
        painter,
        pos2(left, track_y - 30.0),
        pos2(x, track_y - 30.0),
        GREEN,
        2.5,
    );
    painter.circle_filled(pos2(x, track_y), 10.0, PURPLE);
    text(
        painter,
        pos2(area.center().x, area.bottom() - 4.0),
        Align2::CENTER_CENTER,
        format!("Spazio percorso: {distance:.0} m   ·   Spostamento: {displacement:.0} m"),
        16.0,
        TEXT,
    );
}

fn uniform_rectilinear(painter: &Painter, area: Rect, time: f64) {
    let phase = loop_phase(time, 5.0);
    let left = area.left() + 55.0;
    let right = area.right() - 30.0;
    let bottom = area.bottom() - 38.0;
    let top = area.top() + 45.0;
    let start = pos2(left, bottom);
    let end = pos2(right, top);
    let point = start + (end - start) * phase;

    text(
        painter,
        pos2(area.center().x, area.top() + 10.0),
        Align2::CENTER_CENTER,
        "Grafico spazio-tempo del MRU",
        16.0,
        TEXT,
    );
    arrow(painter, start, pos2(left, top - 12.0), MUTED, 1.5);
    arrow(painter, start, pos2(right + 12.0, bottom), MUTED, 1.5);
    text(
        painter,
        pos2(left - 18.0, top),
        Align2::CENTER_CENTER,
        "s",
        17.0,
        TEXT,
    );
    text(
        painter,
        pos2(right, bottom + 20.0),
        Align2::CENTER_CENTER,
        "t",
        17.0,
        TEXT,
    );

    for step in 0..=4 {
        let fraction = step as f32 / 4.0;
        let graph_point = start + (end - start) * fraction;
        line(
            painter,
            graph_point,
            pos2(graph_point.x, bottom),
            PURPLE_LIGHT,
            1.0,
        );
        painter.circle_filled(graph_point, 4.0, PURPLE_LIGHT);
    }
    line(painter, start, end, PURPLE, 3.0);
    line(painter, point, pos2(point.x, bottom), GREEN, 1.5);
    line(painter, point, pos2(left, point.y), GREEN, 1.5);
    painter.circle_filled(point, 8.0, PURPLE);
    text(
        painter,
        pos2(area.center().x, area.bottom() - 4.0),
        Align2::CENTER_CENTER,
        "Una retta: la pendenza è la velocità costante",
        15.0,
        PURPLE,
    );
}

fn uniformly_accelerated(painter: &Painter, area: Rect, time: f64) {
    let phase = loop_phase(time, 5.0);
    let left = area.left() + 35.0;
    let right = area.right() - 35.0;
    let track_y = area.top() + 100.0;
    let x = left + (right - left) * phase * phase;

    text(
        painter,
        pos2(area.center().x, area.top() + 12.0),
        Align2::CENTER_CENTER,
        "MUA: partenza da fermo, accelerazione costante",
        16.0,
        TEXT,
    );
    line(
        painter,
        pos2(left, track_y),
        pos2(right, track_y),
        TRACK,
        4.0,
    );
    line(painter, pos2(left, track_y), pos2(x, track_y), PURPLE, 4.0);

    for tick in 0..=4 {
        let fraction = tick as f32 / 4.0;
        let tick_x = left + (right - left) * fraction * fraction;
        line(
            painter,
            pos2(tick_x, track_y - 7.0),
            pos2(tick_x, track_y + 7.0),
            MUTED,
            1.5,
        );
        text(
            painter,
            pos2(tick_x, track_y + 23.0),
            Align2::CENTER_CENTER,
            format!("{tick} s"),
            12.0,
            MUTED,
        );
    }
    painter.circle_filled(pos2(x, track_y), 11.0, PURPLE);
    text(
        painter,
        pos2(area.center().x, track_y - 28.0),
        Align2::CENTER_CENTER,
        "Intervalli uguali → distanze tra le posizioni sempre maggiori",
        13.0,
        MUTED,
    );
    text(
        painter,
        pos2(area.center().x, area.bottom() - 5.0),
        Align2::CENTER_CENTER,
        "s = ½ · a · t²",
        19.0,
        PURPLE,
    );
}

fn circular(painter: &Painter, area: Rect, time: f64) {
    let phase = (time / 5.0).fract() as f32;
    let center = pos2(area.center().x, area.center().y + 4.0);
    let radius = (area.height() * 0.31).min(area.width() * 0.23);
    let angle = TAU * phase - std::f32::consts::FRAC_PI_2;
    let radial = vec2(angle.cos(), angle.sin());
    let tangent = vec2(-radial.y, radial.x);
    let point = center + radial * radius;

    text(
        painter,
        pos2(area.center().x, area.top() + 8.0),
        Align2::CENTER_CENTER,
        "Moto circolare uniforme",
        16.0,
        TEXT,
    );
    painter.circle_stroke(center, radius, Stroke::new(3.0, TRACK));
    line(painter, center, point, PURPLE_LIGHT, 2.0);
    painter.circle_filled(center, 5.0, TEXT);
    painter.circle_filled(point, 10.0, PURPLE);

    let velocity_end = point + tangent * 52.0;
    arrow(painter, point, velocity_end, GREEN, 3.0);
    text(
        painter,
        velocity_end + tangent * 12.0,
        Align2::CENTER_CENTER,
        "v",
        17.0,
        GREEN,
    );

    let acceleration_end = point - radial * 43.0;
    arrow(painter, point, acceleration_end, RED, 3.0);
    text(
        painter,
        acceleration_end - radial * 14.0,
        Align2::CENTER_CENTER,
        "a_c",
        15.0,
        RED,
    );
    text(
        painter,
        pos2(area.center().x, area.bottom() - 3.0),
        Align2::CENTER_CENTER,
        "v tangente alla circonferenza · a_c verso il centro",
        15.0,
        TEXT,
    );
}
