#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod animations;
mod audio;
mod quiz;

use audio::{AudioPlayer, SoundEffect};
use eframe::egui::{self, Color32, RichText};
use quiz::{QUESTIONS, Question, Topic, question_indices};

const BACKGROUND: Color32 = Color32::from_rgb(247, 245, 252);
const SURFACE: Color32 = Color32::WHITE;
const TEXT: Color32 = Color32::from_rgb(42, 36, 58);
const MUTED: Color32 = Color32::from_rgb(105, 96, 124);
const PURPLE: Color32 = Color32::from_rgb(111, 75, 194);
const PURPLE_DARK: Color32 = Color32::from_rgb(76, 47, 143);
const PURPLE_LIGHT: Color32 = Color32::from_rgb(237, 230, 250);
const BORDER: Color32 = Color32::from_rgb(225, 218, 237);
const GREEN: Color32 = Color32::from_rgb(35, 126, 84);
const GREEN_LIGHT: Color32 = Color32::from_rgb(229, 246, 236);
const RED: Color32 = Color32::from_rgb(181, 61, 70);
const RED_LIGHT: Color32 = Color32::from_rgb(253, 235, 237);
const AMBER_LIGHT: Color32 = Color32::from_rgb(255, 246, 221);
const AMBER: Color32 = Color32::from_rgb(132, 91, 16);

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 780.0])
            .with_min_inner_size([800.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Scienze in gioco · Velocità e movimento",
        options,
        Box::new(|creation_context| {
            configure_style(&creation_context.egui_ctx);
            Ok(Box::<ScienceApp>::default())
        }),
    )
}

fn configure_style(context: &egui::Context) {
    let theme = context.theme();
    context.style_mut_of(theme, |style| {
        style.spacing.item_spacing = egui::vec2(10.0, 12.0);
        style.spacing.button_padding = egui::vec2(14.0, 10.0);
        style.visuals = egui::Visuals {
            panel_fill: BACKGROUND,
            window_fill: BACKGROUND,
            extreme_bg_color: SURFACE,
            hyperlink_color: PURPLE,
            ..egui::Visuals::light()
        };
        style.visuals.selection.bg_fill = PURPLE_LIGHT;
        style.visuals.selection.stroke = egui::Stroke::new(1.0, PURPLE);
    });
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Screen {
    Theory,
    Quiz,
    Results,
}

struct ScienceApp {
    audio: AudioPlayer,
    screen: Screen,
    selected_topic: Topic,
    quiz_topic: Option<Topic>,
    quiz_questions: Vec<usize>,
    current_question: usize,
    selected_answer: Option<usize>,
    score: usize,
    streak: usize,
    best_streak: usize,
    mistakes: Vec<usize>,
    view_revision: u64,
}

impl Default for ScienceApp {
    fn default() -> Self {
        Self {
            audio: AudioPlayer::new(),
            screen: Screen::Theory,
            selected_topic: Topic::Speed,
            quiz_topic: None,
            quiz_questions: Vec::new(),
            current_question: 0,
            selected_answer: None,
            score: 0,
            streak: 0,
            best_streak: 0,
            mistakes: Vec::new(),
            view_revision: 0,
        }
    }
}

impl ScienceApp {
    fn change_screen(&mut self, screen: Screen) {
        self.screen = screen;
        self.view_revision += 1;
    }

    fn start_quiz(&mut self, topic: Option<Topic>) {
        self.quiz_topic = topic;
        self.quiz_questions = question_indices(topic);
        self.current_question = 0;
        self.selected_answer = None;
        self.score = 0;
        self.streak = 0;
        self.best_streak = 0;
        self.mistakes.clear();
        self.change_screen(Screen::Quiz);
    }

    fn current_question(&self) -> Option<Question> {
        let index = *self.quiz_questions.get(self.current_question)?;
        QUESTIONS.get(index).copied()
    }

    fn answer(&mut self, answer: usize) {
        if self.selected_answer.is_some() || answer >= 3 {
            return;
        }

        let Some(question) = self.current_question() else {
            return;
        };

        self.selected_answer = Some(answer);
        if answer == question.correct {
            self.audio.play(SoundEffect::Correct);
            self.score += 1;
            self.streak += 1;
            self.best_streak = self.best_streak.max(self.streak);
        } else {
            self.audio.play(SoundEffect::Wrong);
            self.streak = 0;
            if let Some(question_index) = self.quiz_questions.get(self.current_question) {
                self.mistakes.push(*question_index);
            }
        }
    }

    fn next_question(&mut self) {
        if self.selected_answer.is_none() {
            return;
        }

        if self.current_question + 1 >= self.quiz_questions.len() {
            self.change_screen(Screen::Results);
        } else {
            self.current_question += 1;
            self.selected_answer = None;
            self.view_revision += 1;
        }
    }

    fn handle_keyboard(&mut self, ui: &egui::Ui) {
        if ui.input(|input| input.key_pressed(egui::Key::M)) {
            self.audio.toggle_mute();
        }

        if self.screen != Screen::Quiz {
            return;
        }

        let answer_keys = [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3];
        for (answer, key) in answer_keys.into_iter().enumerate() {
            if ui.input(|input| input.key_pressed(key)) {
                self.answer(answer);
            }
        }

        if self.selected_answer.is_some() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
            self.next_question();
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(10.0);
        ui.label(RichText::new("SCIENZE").size(14.0).strong().color(PURPLE));
        ui.label(RichText::new("In gioco").size(32.0).strong().color(TEXT));
        ui.label(
            RichText::new("Velocità e movimento\nTerza media")
                .size(14.0)
                .color(MUTED),
        );
        ui.add_space(18.0);
        ui.separator();
        ui.add_space(10.0);
        ui.label(
            RichText::new("RIPASSA GLI ARGOMENTI")
                .size(12.0)
                .strong()
                .color(MUTED),
        );
        ui.add_space(4.0);

        for topic in Topic::ALL {
            let selected = self.screen == Screen::Theory && self.selected_topic == topic;
            let fill = if selected {
                PURPLE_LIGHT
            } else {
                Color32::TRANSPARENT
            };
            let color = if selected { PURPLE_DARK } else { TEXT };
            let button = egui::Button::new(RichText::new(topic.name()).size(15.0).color(color))
                .fill(fill)
                .wrap()
                .min_size(egui::vec2(ui.available_width(), 42.0));
            if ui.add(button).clicked() {
                self.selected_topic = topic;
                self.change_screen(Screen::Theory);
            }
        }

        ui.add_space(16.0);
        ui.separator();
        ui.add_space(8.0);
        if primary_button(ui, "Avvia il quiz misto", 46.0).clicked() {
            self.start_quiz(None);
        }
        ui.label(
            RichText::new("18 domande · tutti gli argomenti")
                .size(12.0)
                .color(MUTED),
        );
        ui.add_space(6.0);

        let sound_label = if !self.audio.is_available() {
            "Audio non disponibile"
        } else if self.audio.is_muted() {
            "Suoni disattivati (M)"
        } else {
            "Suoni attivi (M)"
        };
        if secondary_button(ui, sound_label, 38.0).clicked() {
            self.audio.toggle_mute();
        }

        ui.add_space(18.0);
        soft_card(ui, PURPLE_LIGHT, PURPLE_LIGHT, |ui| {
            ui.label(
                RichText::new("COME GIOCARE")
                    .size(12.0)
                    .strong()
                    .color(PURPLE_DARK),
            );
            ui.label(
                RichText::new("Ripassa, scegli una risposta e leggi la spiegazione. A fine quiz puoi rivedere gli errori.")
                    .size(13.0)
                    .color(TEXT),
            );
        });
    }

    fn show_theory(&mut self, ui: &mut egui::Ui) {
        let topic = self.selected_topic;
        let theory = topic.theory();
        let number = Topic::ALL
            .iter()
            .position(|candidate| *candidate == topic)
            .unwrap_or(0)
            + 1;

        section_label(ui, &format!("ARGOMENTO {number} DI 6"), PURPLE);
        ui.label(RichText::new(topic.name()).size(32.0).strong().color(TEXT));
        ui.label(RichText::new(topic.subtitle()).size(17.0).color(MUTED));
        ui.add_space(12.0);

        soft_card(ui, SURFACE, BORDER, |ui| {
            section_label(ui, "DEFINIZIONE", PURPLE);
            ui.label(RichText::new(theory.definition).size(18.0).color(TEXT));
        });

        ui.add_space(10.0);
        soft_card(ui, SURFACE, BORDER, |ui| {
            section_label(ui, "ANIMAZIONE: GUARDA IL MOVIMENTO", PURPLE);
            ui.label(
                RichText::new(animations::caption(topic))
                    .size(15.0)
                    .color(MUTED),
            );
            animations::show(ui, topic);
        });

        ui.add_space(10.0);
        section_label(ui, "FORMULE", MUTED);
        for formula in theory.formulas {
            soft_card(ui, SURFACE, BORDER, |ui| {
                ui.label(
                    RichText::new(formula.expression)
                        .size(24.0)
                        .strong()
                        .monospace()
                        .color(PURPLE_DARK),
                );
                ui.label(RichText::new(formula.description).size(14.0).color(MUTED));
            });
            ui.add_space(2.0);
        }

        ui.add_space(10.0);
        soft_card(ui, SURFACE, BORDER, |ui| {
            section_label(ui, "DA RICORDARE", PURPLE);
            for point in theory.key_points {
                ui.label(RichText::new(format!("•  {point}")).size(15.0).color(TEXT));
            }
        });

        ui.add_space(6.0);
        soft_card(ui, AMBER_LIGHT, AMBER_LIGHT, |ui| {
            section_label(ui, "ESEMPIO SVOLTO", AMBER);
            ui.label(RichText::new(theory.example).size(16.0).color(TEXT));
        });

        ui.add_space(14.0);
        let button_text = format!("Mettiti alla prova: quiz su {}", topic.name());
        if primary_button(ui, &button_text, 50.0).clicked() {
            self.start_quiz(Some(topic));
        }
        ui.label(
            RichText::new("3 domande · correzione e spiegazione immediate")
                .size(13.0)
                .color(MUTED),
        );
        ui.add_space(12.0);
    }

    fn show_quiz(&mut self, ui: &mut egui::Ui) {
        let Some(question) = self.current_question() else {
            self.change_screen(Screen::Results);
            return;
        };
        let total = self.quiz_questions.len();

        ui.horizontal(|ui| {
            if ui
                .button(RichText::new("← Torna al ripasso").size(14.0).color(MUTED))
                .clicked()
            {
                self.change_screen(Screen::Theory);
            }
        });
        if self.screen != Screen::Quiz {
            return;
        }

        let quiz_name = self.quiz_topic.map_or("Quiz misto".to_owned(), |topic| {
            format!("Quiz · {}", topic.name())
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new(quiz_name).size(25.0).strong().color(TEXT));
            ui.separator();
            ui.label(
                RichText::new(format!("Punteggio: {}", self.score))
                    .size(16.0)
                    .strong()
                    .color(PURPLE_DARK),
            );
        });
        ui.add_space(4.0);
        ui.add(
            egui::ProgressBar::new((self.current_question + 1) as f32 / total as f32)
                .desired_width(ui.available_width())
                .fill(PURPLE)
                .text(format!("Domanda {} di {total}", self.current_question + 1)),
        );
        ui.add_space(14.0);

        soft_card(ui, SURFACE, BORDER, |ui| {
            section_label(ui, &question.topic.name().to_uppercase(), PURPLE);
            ui.add_space(4.0);
            ui.label(
                RichText::new(question.prompt)
                    .size(23.0)
                    .strong()
                    .color(TEXT),
            );
            ui.add_space(12.0);

            for (index, option) in question.options.iter().enumerate() {
                let response =
                    answer_button(ui, index, option, self.selected_answer, question.correct);
                if response.clicked() {
                    self.answer(index);
                }
                ui.add_space(2.0);
            }
        });

        if let Some(selected) = self.selected_answer {
            let correct = selected == question.correct;
            let (fill, color, title) = if correct {
                (
                    GREEN_LIGHT,
                    GREEN,
                    format!("Risposta esatta! Serie attuale: {}", self.streak),
                )
            } else {
                (
                    RED_LIGHT,
                    RED,
                    format!(
                        "Non proprio. La risposta giusta è {}.",
                        answer_letter(question.correct)
                    ),
                )
            };

            soft_card(ui, fill, fill, |ui| {
                ui.label(RichText::new(title).size(19.0).strong().color(color));
                ui.label(
                    RichText::new(format!(
                        "La risposta corretta è: {}",
                        question.options[question.correct]
                    ))
                    .size(15.0)
                    .strong()
                    .color(TEXT),
                );
                ui.label(RichText::new(question.explanation).size(16.0).color(TEXT));
            });

            ui.add_space(8.0);
            let is_last = self.current_question + 1 == total;
            let next_text = if is_last {
                "Vedi il risultato →"
            } else {
                "Prossima domanda →"
            };
            if primary_button(ui, next_text, 48.0).clicked() {
                self.next_question();
            }
        } else {
            ui.label(
                RichText::new("Scegli una risposta. Puoi anche usare i tasti 1, 2 e 3.")
                    .size(14.0)
                    .color(MUTED),
            );
        }
        ui.add_space(16.0);
    }

    fn show_results(&mut self, ui: &mut egui::Ui) {
        let total = self.quiz_questions.len();
        let percentage = (self.score * 100).checked_div(total).unwrap_or(0);
        let title = match percentage {
            90..=100 => "Ottimo lavoro!",
            60..=89 => "Buon lavoro!",
            _ => "Continua ad allenarti!",
        };
        let quiz_name = self.quiz_topic.map_or("Quiz misto", Topic::name);

        section_label(ui, "QUIZ COMPLETATO", PURPLE);
        ui.label(RichText::new(title).size(32.0).strong().color(TEXT));
        ui.label(
            RichText::new(format!("{quiz_name} · ecco il tuo risultato"))
                .size(17.0)
                .color(MUTED),
        );
        ui.add_space(12.0);

        soft_card(ui, SURFACE, BORDER, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} / {total}", self.score))
                        .size(42.0)
                        .strong()
                        .color(PURPLE_DARK),
                );
                ui.separator();
                ui.label(
                    RichText::new(format!(
                        "{percentage}% di risposte corrette\nSerie migliore: {} risposte consecutive",
                        self.best_streak
                    ))
                    .size(17.0)
                    .color(TEXT),
                );
            });
            ui.add_space(8.0);
            ui.add(
                egui::ProgressBar::new(self.score as f32 / total.max(1) as f32)
                    .desired_width(ui.available_width())
                    .fill(PURPLE)
                    .text(format!("{percentage}%")),
            );
        });

        ui.add_space(10.0);
        if primary_button(ui, "Riprova il quiz", 48.0).clicked() {
            self.start_quiz(self.quiz_topic);
            return;
        }
        if secondary_button(ui, "Torna al ripasso", 44.0).clicked() {
            self.change_screen(Screen::Theory);
        }

        ui.add_space(14.0);
        if self.mistakes.is_empty() {
            soft_card(ui, GREEN_LIGHT, GREEN_LIGHT, |ui| {
                ui.label(
                    RichText::new("Nessun errore: hai risposto correttamente a tutte le domande!")
                        .size(17.0)
                        .strong()
                        .color(GREEN),
                );
            });
        } else {
            section_label(ui, "RIVEDI GLI ERRORI", RED);
            for question_index in self.mistakes.clone() {
                let question = QUESTIONS[question_index];
                soft_card(ui, SURFACE, BORDER, |ui| {
                    section_label(ui, question.topic.name(), RED);
                    ui.label(
                        RichText::new(question.prompt)
                            .size(17.0)
                            .strong()
                            .color(TEXT),
                    );
                    ui.label(
                        RichText::new(format!(
                            "Risposta corretta: {}",
                            question.options[question.correct]
                        ))
                        .size(15.0)
                        .strong()
                        .color(GREEN),
                    );
                    ui.label(RichText::new(question.explanation).size(15.0).color(TEXT));
                });
                ui.add_space(4.0);
            }
        }
        ui.add_space(16.0);
    }
}

impl eframe::App for ScienceApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.handle_keyboard(ui);

        egui::Panel::left("navigation")
            .exact_size(235.0)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(251, 249, 254))
                    .inner_margin(egui::Margin::same(20)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.sidebar(ui));
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BACKGROUND)
                    .inner_margin(egui::Margin::same(28)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(("main-content", self.view_revision))
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.screen {
                        Screen::Theory => self.show_theory(ui),
                        Screen::Quiz => self.show_quiz(ui),
                        Screen::Results => self.show_results(ui),
                    });
            });
    }
}

fn section_label(ui: &mut egui::Ui, text: &str, color: Color32) {
    ui.label(RichText::new(text).size(12.0).strong().color(color));
}

fn soft_card(
    ui: &mut egui::Ui,
    fill: Color32,
    border: Color32,
    contents: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(14)
        .inner_margin(egui::Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            contents(ui);
        });
}

fn primary_button(ui: &mut egui::Ui, text: &str, height: f32) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .size(16.0)
                .strong()
                .color(Color32::WHITE),
        )
        .fill(PURPLE)
        .stroke(egui::Stroke::new(1.0, PURPLE_DARK))
        .corner_radius(10)
        .min_size(egui::vec2(ui.available_width(), height)),
    )
}

fn secondary_button(ui: &mut egui::Ui, text: &str, height: f32) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).size(15.0).color(PURPLE_DARK))
            .fill(PURPLE_LIGHT)
            .stroke(egui::Stroke::new(1.0, PURPLE_LIGHT))
            .corner_radius(10)
            .min_size(egui::vec2(ui.available_width(), height)),
    )
}

fn answer_letter(index: usize) -> char {
    char::from(b'A' + index as u8)
}

fn answer_button(
    ui: &mut egui::Ui,
    index: usize,
    text: &str,
    selected: Option<usize>,
    correct: usize,
) -> egui::Response {
    let (fill, border, text_color) = match selected {
        None => (SURFACE, BORDER, TEXT),
        Some(_) if index == correct => (GREEN_LIGHT, GREEN, GREEN),
        Some(selected) if index == selected => (RED_LIGHT, RED, RED),
        Some(_) => (BACKGROUND, BORDER, MUTED),
    };
    let label = format!("{}   {text}", answer_letter(index));

    ui.add(
        egui::Button::new(RichText::new(label).size(17.0).color(text_color))
            .fill(fill)
            .stroke(egui::Stroke::new(1.0, border))
            .corner_radius(10)
            .wrap()
            .min_size(egui::vec2(ui.available_width(), 48.0)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_counted_only_once() {
        let mut app = ScienceApp::default();
        app.start_quiz(Some(Topic::Speed));
        let question = app.current_question().unwrap();
        let wrong_answer = (question.correct + 1) % 3;

        app.answer(question.correct);
        app.answer(wrong_answer);

        assert_eq!(app.score, 1);
        assert_eq!(app.selected_answer, Some(question.correct));
        assert!(app.mistakes.is_empty());
    }

    #[test]
    fn a_wrong_answer_is_saved_for_review() {
        let mut app = ScienceApp::default();
        app.start_quiz(Some(Topic::Acceleration));
        let question = app.current_question().unwrap();
        let wrong_answer = (question.correct + 1) % 3;

        app.answer(wrong_answer);

        assert_eq!(app.score, 0);
        assert_eq!(app.streak, 0);
        assert_eq!(app.mistakes.len(), 1);

        app.next_question();
        assert_eq!(app.current_question, 1);
        assert_eq!(app.selected_answer, None);
    }

    #[test]
    fn a_topic_quiz_finishes_with_the_correct_score() {
        let mut app = ScienceApp::default();
        app.start_quiz(Some(Topic::Motion));

        for question_number in 0..3 {
            assert_eq!(app.current_question, question_number);
            let question = app.current_question().unwrap();
            app.answer(question.correct);
            app.next_question();
        }

        assert_eq!(app.screen, Screen::Results);
        assert_eq!(app.score, 3);
        assert_eq!(app.best_streak, 3);
        assert!(app.mistakes.is_empty());
    }
}
