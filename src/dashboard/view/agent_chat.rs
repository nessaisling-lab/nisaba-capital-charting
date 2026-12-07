use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Element, Length, Color};

use crate::state::{Dashboard, Message};
use crate::theme;

pub fn agent_chatbox<'a>(state: &'a Dashboard) -> Element<'a, Message> {
    let mut messages_col = column![].spacing(12).padding(10);
    
    for (role, content) in &state.agent_chat_history {
        let is_user = role == "user";
        
        let msg_text = text(content.clone())
            .size(14)
            .color(if is_user { Color { a: 0.85, ..theme::palette().ink } } else { theme::palette().gold });
            
        let msg_container = container(msg_text)
            .padding(10)
            .style(move |_t: &iced::Theme| {
                let p = theme::palette();
                if is_user {
                    container::Style {
                        background: Some(iced::Background::Color(Color { a: 0.15, ..p.ink })),
                        border: iced::Border { 
                            radius: iced::border::Radius {
                                top_left: 8.0,
                                top_right: 8.0,
                                bottom_right: 0.0,
                                bottom_left: 8.0,
                            },
                            ..Default::default() 
                        },
                        ..Default::default()
                    }
                } else {
                    container::Style {
                        background: None,
                        border: iced::Border { 
                            color: p.gold,
                            width: 1.0,
                            radius: 2.0.into(),
                        },
                        ..Default::default()
                    }
                }
            });
            
        let row = if is_user {
            row![iced::widget::Space::new().width(Length::Fill), msg_container]
        } else {
            row![msg_container, iced::widget::Space::new().width(Length::Fill)]
        };
        
        messages_col = messages_col.push(row);
    }
    
    let chat_scroll = scrollable(messages_col).height(Length::Fill);
    
    let input_row = row![
        text_input("Ask Ziqpu...", &state.agent_chat_input)
            .on_input(Message::AgentChatInput)
            .on_submit(Message::AgentChatSubmit)
            .padding(10)
            .size(16),
        button("Send")
            .on_press(Message::AgentChatSubmit)
            .padding(10)
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let dock_label = if state.agent_chatbox_docked { "Float" } else { "Dock" };
    let dock_btn = button(text(dock_label).size(12))
        .on_press(Message::ToggleAgentChatboxDock)
        .padding(5);

    let header = row![
        text("\u{1202D} Ziqpu")
            .font(crate::font::DISPLAY)
            .size(20)
            .color(theme::palette().gold)
            .width(Length::Fill),
        dock_btn,
        button(text("X").size(12))
            .on_press(Message::ToggleAgentChatbox)
            .padding(5)
    ]
    .align_y(Alignment::Center)
    .spacing(8);

    let (w, h) = if state.agent_chatbox_docked {
        (360.0, Length::Fill)
    } else {
        (320.0, Length::Fixed(400.0))
    };

    let is_docked = state.agent_chatbox_docked;

    container(
        column![header, chat_scroll, input_row]
            .spacing(15)
    )
    .width(w)
    .height(h)
    .padding(20)
    .style(move |_t: &iced::Theme| {
        let p = theme::palette();
        container::Style {
            background: Some(iced::Background::Color(Color { a: 0.85, ..p.surface })),
            border: iced::Border {
                color: Color { a: 0.3, ..p.gold },
                width: 1.0,
                radius: iced::border::Radius {
                    top_left: 12.0,
                    top_right: if is_docked { 0.0 } else { 12.0 },
                    bottom_right: if is_docked { 0.0 } else { 12.0 },
                    bottom_left: 12.0,
                },
            },
            ..Default::default()
        }
    })
    .into()
}
