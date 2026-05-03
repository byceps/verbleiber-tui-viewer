/*
 * Copyright 2026 Jochen Kupperschmidt
 * License: MIT
 */

use anyhow::Result;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind};
use jiff::Timestamp;
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect, Spacing};
use ratatui::style::Stylize;
use ratatui::symbols::merge::MergeStrategy;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Padding, Paragraph, Widget};
use ratatui::{DefaultTerminal, Frame};

use crate::api_model::{Overview, Whereabouts};
use crate::time::format_time_ago;

#[derive(Debug)]
pub(crate) struct UiApp {
    exit_requested: bool,
    overview: Overview,
}

impl UiApp {
    pub(crate) fn new(overview: Overview) -> Self {
        Self {
            exit_requested: false,
            overview,
        }
    }
    pub(crate) fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit_requested {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let vertical_layout =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).spacing(1);
        let [top_area, main_area] = frame.area().layout(&vertical_layout);

        let top_bar_widget = TopBarWidget {
            party_title: self.overview.party.title.clone(),
        };
        frame.render_widget(top_bar_widget, top_area);

        let overview_widget = OverviewWidget {
            overview: self.overview.clone(),
        };
        frame.render_widget(overview_widget, main_area);
    }

    fn handle_events(&mut self) -> Result<()> {
        match crossterm::event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit_requested = true;
    }
}

struct TopBarWidget {
    party_title: String,
}

impl Widget for TopBarWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)]).spacing(4);

        let [left_area, right_area] = area.layout(&layout);

        Span::from(format!("Verbleiber Screen for {}", self.party_title))
            .bold()
            .cyan()
            .into_left_aligned_line()
            .render(left_area, buf);

        Span::from("Press 'q' to quit.")
            .into_right_aligned_line()
            .render(right_area, buf);
    }
}

struct OverviewWidget {
    overview: Overview,
}

impl Widget for OverviewWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let column_count = self.overview.whereabouts_list.len();

        let mut horizontal_constraints = vec![];
        for _ in 1..=column_count {
            horizontal_constraints.push(Constraint::Min(8));
        }

        let columns_layout = Layout::horizontal(horizontal_constraints)
            .spacing(Spacing::Overlap(1))
            .split(area);

        let mut whereabouts = self.overview.whereabouts_list;
        whereabouts.sort_by_key(|w| w.position);

        for (index, whereabouts) in whereabouts.clone().into_iter().enumerate() {
            let widget = WhereaboutsWidget { whereabouts };
            let column_area = columns_layout[index];
            widget.render(column_area, buf);
        }
    }
}

struct WhereaboutsWidget {
    whereabouts: Whereabouts,
}

impl Widget for WhereaboutsWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut lines = vec![];

        let whereabouts = self.whereabouts;

        let now = Timestamp::now();

        let statuses = &whereabouts.statuses.clone();
        if !whereabouts.hidden_if_empty || !statuses.is_empty() {
            for status in statuses {
                let mut user_screen_name_span = Span::from(
                    status
                        .user
                        .screen_name
                        .clone()
                        .unwrap_or("unknown".to_string())
                        .to_string(),
                );
                user_screen_name_span = if status.stale {
                    user_screen_name_span.gray().dim()
                } else {
                    user_screen_name_span.bold().yellow()
                };

                let time_ago_str = format_time_ago(status.set_at, now);
                let mut time_ago_span = Span::from(format!(" ({})", time_ago_str));
                time_ago_span = if status.stale {
                    time_ago_span.red().dim()
                } else {
                    time_ago_span.magenta()
                };

                lines.push(Line::from_iter([user_screen_name_span, time_ago_span]));
            }
        }

        let text = Text::from(lines);

        let mut whereabouts_name_span = Span::from(format!(" {} ", whereabouts.name)).bold();
        if !statuses.is_empty() {
            whereabouts_name_span = whereabouts_name_span.green();
        }

        let block = Block::bordered()
            .padding(Padding::symmetric(2, 1))
            .title(whereabouts_name_span)
            .title(
                Span::from(format!(" ( {} ) ", &whereabouts.statuses.len()))
                    .into_right_aligned_line(),
            )
            .merge_borders(MergeStrategy::Exact);

        Paragraph::new(text).block(block).render(area, buf);
    }
}
