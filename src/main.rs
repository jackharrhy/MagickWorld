use eframe::egui;
use egui_snarl::{
    ui::{AnyPins, PinInfo, SnarlStyle, SnarlViewer, WireStyle},
    InPin, InPinId, NodeId, OutPin, OutPinId, Snarl,
};

fn format_float(v: f64) -> String {
    let v = (v * 1000.0).round() / 1000.0;
    format!("{v}")
}

const STRING_COLOR: egui::Color32 = egui::Color32::from_rgb(0x00, 0xb0, 0x00);
const NUMBER_COLOR: egui::Color32 = egui::Color32::from_rgb(0xb0, 0x00, 0x00);
const IMAGE_COLOR: egui::Color32 = egui::Color32::from_rgb(0xb0, 0x00, 0xb0);
const UNTYPED_COLOR: egui::Color32 = egui::Color32::from_rgb(0xb0, 0xb0, 0xb0);

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([800.0, 650.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "MagickWorld",
        options,
        Box::new(|_cc| Ok(Box::<MagickWorldApp>::default())),
    )
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
enum MagickWorldNode {
    Sink,
    Number(f64),
    String(String),
    ShowImage(String),
}

impl MagickWorldNode {
    const fn name(&self) -> &str {
        match self {
            MagickWorldNode::Sink => "Sink",
            MagickWorldNode::Number(_) => "Number",
            MagickWorldNode::String(_) => "String",
            MagickWorldNode::ShowImage(_) => "ShowImage",
        }
    }

    fn number_out(&self) -> f64 {
        match self {
            MagickWorldNode::Number(value) => *value,
            _ => unreachable!(),
        }
    }

    fn number_in(&mut self, idx: usize) -> &mut f64 {
        match self {
            _ => unreachable!(),
        }
    }

    fn label_in(&mut self, idx: usize) -> &str {
        match self {
            MagickWorldNode::ShowImage(_) if idx == 0 => "URL",
            _ => unreachable!(),
        }
    }

    fn string_out(&self) -> &str {
        match self {
            MagickWorldNode::String(value) => value,
            _ => unreachable!(),
        }
    }

    fn string_in(&mut self) -> &mut String {
        match self {
            MagickWorldNode::ShowImage(uri) => uri,
            _ => unreachable!(),
        }
    }
}

struct MagickWorldViewer;

impl SnarlViewer<MagickWorldNode> for MagickWorldViewer {
    #[inline]
    fn connect(&mut self, from: &OutPin, to: &InPin, snarl: &mut Snarl<MagickWorldNode>) {
        // Validate connection
        #[allow(clippy::match_same_arms)] // For match clarity
        match (&snarl[from.id.node], &snarl[to.id.node]) {
            (MagickWorldNode::Sink, _) => {
                unreachable!("Sink node has no outputs")
            }
            (_, MagickWorldNode::Sink) => {}
            (_, MagickWorldNode::Number(_)) => {
                unreachable!("Number node has no inputs")
            }
            (_, MagickWorldNode::String(_)) => {
                unreachable!("String node has no inputs")
            }
            (MagickWorldNode::Number(_), MagickWorldNode::ShowImage(_)) => {
                return;
            }
            (MagickWorldNode::ShowImage(_), MagickWorldNode::ShowImage(_)) => {
                return;
            }
            (MagickWorldNode::String(_), MagickWorldNode::ShowImage(_)) => {}
        }

        for &remote in &to.remotes {
            snarl.disconnect(remote, to.id);
        }

        snarl.connect(from.id, to.id);
    }

    fn title(&mut self, node: &MagickWorldNode) -> String {
        match node {
            MagickWorldNode::Sink => "Sink".to_owned(),
            MagickWorldNode::Number(_) => "Number".to_owned(),
            MagickWorldNode::String(_) => "String".to_owned(),
            MagickWorldNode::ShowImage(_) => "Show image".to_owned(),
        }
    }

    fn inputs(&mut self, node: &MagickWorldNode) -> usize {
        match node {
            MagickWorldNode::Sink | MagickWorldNode::ShowImage(_) => 1,
            MagickWorldNode::Number(_) | MagickWorldNode::String(_) => 0,
        }
    }

    fn outputs(&mut self, node: &MagickWorldNode) -> usize {
        match node {
            MagickWorldNode::Sink => 0,
            MagickWorldNode::Number(_)
            | MagickWorldNode::String(_)
            | MagickWorldNode::ShowImage(_) => 1,
        }
    }

    #[allow(clippy::too_many_lines)]
    fn show_input(
        &mut self,
        pin: &InPin,
        ui: &mut egui::Ui,
        scale: f32,
        snarl: &mut Snarl<MagickWorldNode>,
    ) -> PinInfo {
        match snarl[pin.id.node] {
            MagickWorldNode::Sink => {
                assert_eq!(pin.id.input, 0, "Sink node has only one input");

                match &*pin.remotes {
                    [] => {
                        ui.label("None");
                        PinInfo::circle().with_fill(UNTYPED_COLOR)
                    }
                    [remote] => match snarl[remote.node] {
                        MagickWorldNode::Sink => unreachable!("Sink node has no outputs"),
                        MagickWorldNode::Number(value) => {
                            assert_eq!(remote.output, 0, "Number node has only one output");
                            ui.label(format_float(value));
                            PinInfo::circle().with_fill(NUMBER_COLOR)
                        }
                        MagickWorldNode::String(ref value) => {
                            assert_eq!(remote.output, 0, "String node has only one output");
                            ui.label(format!("{value:?}"));

                            PinInfo::circle().with_fill(STRING_COLOR).with_wire_style(
                                WireStyle::AxisAligned {
                                    corner_radius: 10.0,
                                },
                            )
                        }
                        MagickWorldNode::ShowImage(ref uri) => {
                            assert_eq!(remote.output, 0, "ShowImage node has only one output");

                            let image = eframe::egui::Image::new(uri)
                                .fit_to_original_size(scale)
                                .show_loading_spinner(true);
                            ui.add(image);

                            PinInfo::circle().with_fill(IMAGE_COLOR)
                        }
                    },
                    _ => unreachable!("Sink input has only one wire"),
                }
            }
            MagickWorldNode::Number(_) => {
                unreachable!("Number node has no inputs")
            }
            MagickWorldNode::String(_) => {
                unreachable!("String node has no inputs")
            }
            MagickWorldNode::ShowImage(_) => match &*pin.remotes {
                [] => {
                    let input = snarl[pin.id.node].string_in();
                    eframe::egui::TextEdit::singleline(input)
                        .clip_text(false)
                        .desired_width(0.0)
                        .margin(ui.spacing().item_spacing)
                        .show(ui);
                    PinInfo::circle().with_fill(STRING_COLOR).with_wire_style(
                        WireStyle::AxisAligned {
                            corner_radius: 10.0,
                        },
                    )
                }
                [remote] => {
                    let new_value = snarl[remote.node].string_out().to_owned();

                    eframe::egui::TextEdit::singleline(&mut &*new_value)
                        .clip_text(false)
                        .desired_width(0.0)
                        .margin(ui.spacing().item_spacing)
                        .show(ui);

                    let input = snarl[pin.id.node].string_in();
                    *input = new_value;

                    PinInfo::circle().with_fill(STRING_COLOR).with_wire_style(
                        WireStyle::AxisAligned {
                            corner_radius: 10.0,
                        },
                    )
                }
                _ => unreachable!("Sink input has only one wire"),
            },
        }
    }

    fn show_output(
        &mut self,
        pin: &OutPin,
        ui: &mut egui::Ui,
        _scale: f32,
        snarl: &mut Snarl<MagickWorldNode>,
    ) -> PinInfo {
        match snarl[pin.id.node] {
            MagickWorldNode::Sink => {
                unreachable!("Sink node has no outputs")
            }
            MagickWorldNode::Number(ref mut value) => {
                assert_eq!(pin.id.output, 0, "Number node has only one output");
                ui.add(eframe::egui::DragValue::new(value));
                PinInfo::circle().with_fill(NUMBER_COLOR)
            }
            MagickWorldNode::String(ref mut value) => {
                assert_eq!(pin.id.output, 0, "String node has only one output");
                let edit = eframe::egui::TextEdit::singleline(value)
                    .clip_text(false)
                    .desired_width(0.0)
                    .margin(ui.spacing().item_spacing);
                ui.add(edit);
                PinInfo::circle()
                    .with_fill(STRING_COLOR)
                    .with_wire_style(WireStyle::AxisAligned {
                        corner_radius: 10.0,
                    })
            }
            MagickWorldNode::ShowImage(_) => {
                ui.allocate_at_least(eframe::egui::Vec2::ZERO, eframe::egui::Sense::hover());
                PinInfo::circle().with_fill(IMAGE_COLOR)
            }
        }
    }

    fn has_graph_menu(&mut self, _pos: egui::Pos2, _snarl: &mut Snarl<MagickWorldNode>) -> bool {
        true
    }

    fn show_graph_menu(
        &mut self,
        pos: egui::Pos2,
        ui: &mut egui::Ui,
        _scale: f32,
        snarl: &mut Snarl<MagickWorldNode>,
    ) {
        ui.label("Add node");
        show_add_node_menu(ui, pos, snarl);
    }

    fn has_dropped_wire_menu(
        &mut self,
        _src_pins: AnyPins,
        _snarl: &mut Snarl<MagickWorldNode>,
    ) -> bool {
        true
    }

    fn show_dropped_wire_menu(
        &mut self,
        pos: eframe::egui::Pos2,
        ui: &mut egui::Ui,
        _scale: f32,
        src_pins: AnyPins,
        snarl: &mut Snarl<MagickWorldNode>,
    ) {
        type PinCompat = usize;
        const PIN_NUM: PinCompat = 1;
        const PIN_STR: PinCompat = 2;
        const PIN_IMG: PinCompat = 4;
        const PIN_SINK: PinCompat = PIN_NUM | PIN_STR | PIN_IMG;

        const fn pin_out_compat(node: &MagickWorldNode) -> PinCompat {
            match node {
                MagickWorldNode::Sink => 0,
                MagickWorldNode::String(_) => PIN_STR,
                MagickWorldNode::ShowImage(_) => PIN_IMG,
                MagickWorldNode::Number(_) => PIN_NUM,
            }
        }

        const fn pin_in_compat(node: &MagickWorldNode, pin: usize) -> PinCompat {
            match node {
                MagickWorldNode::Sink => PIN_SINK,
                MagickWorldNode::Number(_) | MagickWorldNode::String(_) => 0,
                MagickWorldNode::ShowImage(_) => PIN_STR,
            }
        }

        ui.label("Add node");

        match src_pins {
            AnyPins::Out(src_pins) => {
                assert!(
                    src_pins.len() == 1,
                    "There's no concept of multi-input nodes in this demo"
                );

                let src_pin = src_pins[0];
                let src_out_ty = pin_out_compat(snarl.get_node(src_pin.node).unwrap());
                let dst_in_candidates = [
                    (
                        "Sink",
                        (|| MagickWorldNode::Sink) as fn() -> MagickWorldNode,
                        PIN_SINK,
                    ),
                    (
                        "Show Image",
                        || MagickWorldNode::ShowImage(String::new()),
                        PIN_STR,
                    ),
                ];

                for (name, ctor, in_ty) in dst_in_candidates {
                    if src_out_ty & in_ty != 0 && ui.button(name).clicked() {
                        // Create new node.
                        let new_node = snarl.insert_node(pos, ctor());
                        let dst_pin = InPinId {
                            node: new_node,
                            input: 0,
                        };

                        // Connect the wire.
                        snarl.connect(src_pin, dst_pin);
                        ui.close_menu();
                    }
                }
            }
            AnyPins::In(pins) => {
                let all_src_types = pins.iter().fold(0, |acc, pin| {
                    acc | pin_in_compat(snarl.get_node(pin.node).unwrap(), pin.input)
                });

                let dst_out_candidates = [
                    (
                        "Number",
                        (|| MagickWorldNode::Number(0.)) as fn() -> MagickWorldNode,
                        PIN_NUM,
                    ),
                    ("String", || MagickWorldNode::String(String::new()), PIN_STR),
                    (
                        "Show Image",
                        || MagickWorldNode::ShowImage(String::new()),
                        PIN_IMG,
                    ),
                ];

                for (name, ctor, out_ty) in dst_out_candidates {
                    if all_src_types & out_ty != 0 && ui.button(name).clicked() {
                        // Create new node.
                        let new_node = ctor();
                        let dst_ty = pin_out_compat(&new_node);

                        let new_node = snarl.insert_node(pos, new_node);
                        let dst_pin = OutPinId {
                            node: new_node,
                            output: 0,
                        };

                        for src_pin in pins {
                            let src_ty =
                                pin_in_compat(snarl.get_node(src_pin.node).unwrap(), src_pin.input);
                            if src_ty & dst_ty != 0 {
                                snarl.drop_inputs(*src_pin);
                                snarl.connect(dst_pin, *src_pin);
                                ui.close_menu();
                            }
                        }
                    }
                }
            }
        };
    }

    fn has_node_menu(&mut self, _node: &MagickWorldNode) -> bool {
        true
    }

    fn show_node_menu(
        &mut self,
        node: NodeId,
        _inputs: &[InPin],
        _outputs: &[OutPin],
        ui: &mut egui::Ui,
        _scale: f32,
        snarl: &mut Snarl<MagickWorldNode>,
    ) {
        ui.label("Node menu");
        if ui.button("Remove").clicked() {
            snarl.remove_node(node);
            ui.close_menu();
        }
    }

    fn has_on_hover_popup(&mut self, _: &MagickWorldNode) -> bool {
        true
    }

    fn show_on_hover_popup(
        &mut self,
        node: NodeId,
        _inputs: &[InPin],
        _outputs: &[OutPin],
        ui: &mut egui::Ui,
        _scale: f32,
        snarl: &mut Snarl<MagickWorldNode>,
    ) {
        match snarl[node] {
            MagickWorldNode::Sink => {
                ui.label("Displays anything connected to it");
            }
            MagickWorldNode::Number(_) => {
                ui.label("Outputs integer value");
            }
            MagickWorldNode::String(_) => {
                ui.label("Outputs string value");
            }
            MagickWorldNode::ShowImage(_) => {
                ui.label("Displays image from URL in input");
            }
        }
    }

    fn header_frame(
        &mut self,
        frame: egui::Frame,
        node: NodeId,
        _inputs: &[InPin],
        _outputs: &[OutPin],
        snarl: &Snarl<MagickWorldNode>,
    ) -> egui::Frame {
        match snarl[node] {
            MagickWorldNode::Sink => frame.fill(egui::Color32::from_rgb(70, 70, 80)),
            MagickWorldNode::Number(_) => frame.fill(egui::Color32::from_rgb(70, 40, 40)),
            MagickWorldNode::String(_) => frame.fill(egui::Color32::from_rgb(40, 70, 40)),
            MagickWorldNode::ShowImage(_) => frame.fill(egui::Color32::from_rgb(40, 40, 70)),
        }
    }
}

fn show_add_node_menu(ui: &mut egui::Ui, pos: egui::Pos2, snarl: &mut Snarl<MagickWorldNode>) {
    if ui.button("Number").clicked() {
        snarl.insert_node(pos, MagickWorldNode::Number(0.0));
        ui.close_menu();
    }
    if ui.button("String").clicked() {
        snarl.insert_node(pos, MagickWorldNode::String(String::new()));
        ui.close_menu();
    }
    if ui.button("Show image").clicked() {
        snarl.insert_node(pos, MagickWorldNode::ShowImage(String::new()));
        ui.close_menu();
    }
    if ui.button("Sink").clicked() {
        snarl.insert_node(pos, MagickWorldNode::Sink);
        ui.close_menu();
    }
}

#[derive(Default)]
struct MagickWorldApp {
    snarl: Snarl<MagickWorldNode>,
    style: SnarlStyle,
    dropped_files: Vec<egui::DroppedFile>,
    picked_path: Option<String>,
}

impl eframe::App for MagickWorldApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Open…").clicked() {
                        if let Some(path) = rfd::FileDialog::new().pick_file() {
                            self.picked_path = Some(path.display().to_string());
                        }
                    }

                    ui.separator();

                    if ui.button("Quit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                ui.separator();

                ui.menu_button("Add", |ui| {
                    let pos = ctx.pointer_hover_pos().unwrap_or_default();
                    show_add_node_menu(ui, pos, &mut self.snarl);
                });

                if ui.button("Clear All").clicked() {
                    self.snarl = Snarl::default();
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::widgets::global_theme_preference_switch(ui);

                    ui.separator();

                    use egui::special_emojis::GITHUB;
                    ui.hyperlink_to(
                        egui::RichText::new(GITHUB),
                        "https://github.com/jackharrhy/MagickWorld",
                    );
                });
            });
        });

        egui::TopBottomPanel::bottom("bottom_panel").show(ctx, |ui| {
            ui.label("Drag-and-drop files onto the window!");

            if let Some(picked_path) = &self.picked_path {
                ui.horizontal(|ui| {
                    ui.label("Picked file:");
                    ui.monospace(picked_path);
                });
            }

            if !self.dropped_files.is_empty() {
                ui.group(|ui| {
                    ui.label("Dropped files:");

                    for file in &self.dropped_files {
                        let mut info = if let Some(path) = &file.path {
                            path.display().to_string()
                        } else if !file.name.is_empty() {
                            file.name.clone()
                        } else {
                            "???".to_owned()
                        };

                        let mut additional_info = vec![];
                        if !file.mime.is_empty() {
                            additional_info.push(format!("type: {}", file.mime));
                        }
                        if let Some(bytes) = &file.bytes {
                            additional_info.push(format!("{} bytes", bytes.len()));
                        }
                        if !additional_info.is_empty() {
                            info += &format!(" ({})", additional_info.join(", "));
                        }

                        ui.label(info);
                    }
                });
            }
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            self.snarl
                .show(&mut MagickWorldViewer, &self.style, "snarl", ui);
        });

        preview_files_being_dropped(ctx);

        ctx.input(|i| {
            if !i.raw.dropped_files.is_empty() {
                self.dropped_files.clone_from(&i.raw.dropped_files);
            }
        });
    }
}

fn preview_files_being_dropped(ctx: &egui::Context) {
    use egui::{Align2, Color32, Id, LayerId, Order, TextStyle};
    use std::fmt::Write as _;

    if !ctx.input(|i| i.raw.hovered_files.is_empty()) {
        let text = ctx.input(|i| {
            let mut text = "Dropping files:\n".to_owned();
            for file in &i.raw.hovered_files {
                if let Some(path) = &file.path {
                    write!(text, "\n{}", path.display()).ok();
                } else if !file.mime.is_empty() {
                    write!(text, "\n{}", file.mime).ok();
                } else {
                    text += "\n???";
                }
            }
            text
        });

        let painter =
            ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("file_drop_target")));

        let screen_rect = ctx.screen_rect();
        painter.rect_filled(screen_rect, 0.0, Color32::from_black_alpha(192));
        painter.text(
            screen_rect.center(),
            Align2::CENTER_CENTER,
            text,
            TextStyle::Heading.resolve(&ctx.style()),
            Color32::WHITE,
        );
    }
}
