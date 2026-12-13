use crate::customglyph::*;
use crate::tabbar::{TabBarItem, TabEntry};
use crate::termwindow::box_model::*;
use crate::termwindow::render::corners::*;

use crate::termwindow::render::window_buttons::window_button_element;
use crate::termwindow::{UIItem, UIItemType};
use crate::utilsprites::RenderMetrics;
use config::{Dimension, DimensionContext, TabBarColors};
use std::rc::Rc;
use wezterm_font::LoadedFont;
use wezterm_term::color::{ColorAttribute, ColorPalette};
use window::color::LinearRgba;
use window::{IntegratedTitleButtonAlignment, IntegratedTitleButtonStyle, WindowOps};

const X_BUTTON: &[Poly] = &[
    Poly {
        path: &[
            PolyCommand::MoveTo(BlockCoord::One, BlockCoord::Zero),
            PolyCommand::LineTo(BlockCoord::Zero, BlockCoord::One),
        ],
        intensity: BlockAlpha::Full,
        style: PolyStyle::Outline,
    },
    Poly {
        path: &[
            PolyCommand::MoveTo(BlockCoord::Zero, BlockCoord::Zero),
            PolyCommand::LineTo(BlockCoord::One, BlockCoord::One),
        ],
        intensity: BlockAlpha::Full,
        style: PolyStyle::Outline,
    },
];

const PLUS_BUTTON: &[Poly] = &[
    Poly {
        path: &[
            PolyCommand::MoveTo(BlockCoord::Frac(1, 2), BlockCoord::Zero),
            PolyCommand::LineTo(BlockCoord::Frac(1, 2), BlockCoord::One),
        ],
        intensity: BlockAlpha::Full,
        style: PolyStyle::Outline,
    },
    Poly {
        path: &[
            PolyCommand::MoveTo(BlockCoord::Zero, BlockCoord::Frac(1, 2)),
            PolyCommand::LineTo(BlockCoord::One, BlockCoord::Frac(1, 2)),
        ],
        intensity: BlockAlpha::Full,
        style: PolyStyle::Outline,
    },
];

impl crate::TermWindow {
    pub fn invalidate_fancy_tab_bar(&mut self) {
        self.fancy_tab_bar.take();
    }

    pub fn build_fancy_tab_bar(&self, palette: &ColorPalette) -> anyhow::Result<ComputedElement> {
        let tab_bar_height = self.tab_bar_pixel_height()?;
        let font = self.fonts.title_font()?;
        let metrics = RenderMetrics::with_font_metrics(&font.metrics());
        let items = self.tab_bar.items();
        let colors = self
            .config
            .colors
            .as_ref()
            .and_then(|c| c.tab_bar.as_ref())
            .cloned()
            .unwrap_or_else(TabBarColors::default);

        let mut left_status = vec![];
        let mut left_eles = vec![];
        let mut right_eles = vec![];
        let bar_colors = ElementColors {
            border: BorderColor::default(),
            // The terminal canvas already covers the full window. Do not
            // paint an opaque second layer over it when using transparency.
            bg: if self.config.window_background_opacity != 1.0 {
                LinearRgba::TRANSPARENT
            } else if self.focused.is_some() {
                self.config.window_frame.active_titlebar_bg.to_linear()
            } else {
                self.config.window_frame.inactive_titlebar_bg.to_linear()
            }
            .into(),
            text: if self.focused.is_some() {
                self.config.window_frame.active_titlebar_fg
            } else {
                self.config.window_frame.inactive_titlebar_fg
            }
            .to_linear()
            .into(),
        };
        let tab_vertical_alignment = VerticalAlign::Middle;

        let item_to_elem = |item: &TabEntry| -> Element {
            let mut element = Element::with_line(&font, &item.title, palette);
            // Status titles also contain palette-derived backgrounds. Keep
            // those text runs transparent to preserve the continuous header.
            if let ElementContent::Children(kids) = &mut element.content {
                for kid in kids {
                    kid.colors.bg = LinearRgba::TRANSPARENT.into();
                }
            }
            let bg_color = item
                .title
                .get_cell(0)
                .and_then(|c| match c.attrs().background() {
                    ColorAttribute::Default => None,
                    col => Some(palette.resolve_bg(col)),
                });
            let fg_color = item
                .title
                .get_cell(0)
                .and_then(|c| match c.attrs().foreground() {
                    ColorAttribute::Default => None,
                    col => Some(palette.resolve_fg(col)),
                });

            let new_tab = colors.new_tab();
            let new_tab_hover = colors.new_tab_hover();
            let active_tab = colors.active_tab();

            match item.item {
                TabBarItem::RightStatus | TabBarItem::LeftStatus | TabBarItem::None => element
                    .item_type(UIItemType::TabBar(TabBarItem::None))
                    .line_height(Some(1.75))
                    .margin(BoxDimension {
                        left: Dimension::Cells(0.),
                        right: Dimension::Cells(0.),
                        top: Dimension::Cells(0.0),
                        bottom: Dimension::Cells(0.),
                    })
                    .padding(BoxDimension {
                        left: Dimension::Cells(0.5),
                        right: Dimension::Cells(0.),
                        top: Dimension::Cells(0.),
                        bottom: Dimension::Cells(0.),
                    })
                    .border(BoxDimension::new(Dimension::Pixels(0.)))
                    .colors(bar_colors.clone()),
                TabBarItem::NewTabButton => Element::new(
                    &font,
                    ElementContent::Poly {
                        line_width: metrics.underline_height.max(2),
                        poly: SizedPoly {
                            poly: PLUS_BUTTON,
                            width: Dimension::Pixels(metrics.cell_size.height as f32 / 2.),
                            height: Dimension::Pixels(metrics.cell_size.height as f32 / 2.),
                        },
                    },
                )
                .vertical_align(VerticalAlign::Middle)
                .item_type(UIItemType::TabBar(item.item.clone()))
                .margin(BoxDimension {
                    left: Dimension::Cells(0.5),
                    right: Dimension::Cells(0.),
                    top: Dimension::Cells(0.2),
                    bottom: Dimension::Cells(0.),
                })
                .padding(BoxDimension {
                    left: Dimension::Cells(0.5),
                    right: Dimension::Cells(0.5),
                    top: Dimension::Cells(0.2),
                    bottom: Dimension::Cells(0.25),
                })
                .border(BoxDimension::new(Dimension::Pixels(1.)))
                .colors(ElementColors {
                    border: BorderColor::default(),
                    bg: new_tab.bg_color.to_linear().into(),
                    text: new_tab.fg_color.to_linear().into(),
                })
                .hover_colors(Some(ElementColors {
                    border: BorderColor::default(),
                    bg: new_tab_hover.bg_color.to_linear().into(),
                    text: new_tab_hover.fg_color.to_linear().into(),
                })),
                TabBarItem::Tab { active, .. } => {
                    // The capsule owns its background and hover state. For
                    // single-colour titles (including Celluloid), inherit its
                    // current foreground so hovering updates text and fill
                    // together. Preserve explicitly multicoloured titles.
                    if let ElementContent::Children(kids) = &mut element.content {
                        let uniform_text = kids.first().map_or(false, |first| {
                            kids.iter().all(|kid| kid.colors.text == first.colors.text)
                        });
                        for kid in kids {
                            if uniform_text {
                                kid.colors.text = InheritableColor::Inherited;
                            }
                        }
                    }
                    let tab_colors = if active { active_tab } else { colors.inactive_tab() };
                    let bg = bg_color.unwrap_or_else(|| tab_colors.bg_color.into()).to_linear();
                    let fg = fg_color.unwrap_or_else(|| tab_colors.fg_color.into()).to_linear();
                    let radius = Dimension::Pixels(metrics.cell_size.height as f32 * 0.68);
                    let corner = |poly: &'static [Poly]| SizedPoly {
                        width: radius,
                        height: radius,
                        poly,
                    };
                    let element = element
                        .vertical_align(VerticalAlign::Middle)
                        .item_type(UIItemType::TabBar(item.item.clone()))
                        .margin(BoxDimension {
                            left: Dimension::Cells(0.35),
                            right: Dimension::Cells(0.35),
                            top: Dimension::Cells(0.),
                            bottom: Dimension::Cells(0.),
                        })
                        .padding(BoxDimension {
                            left: Dimension::Cells(1.0),
                            right: Dimension::Cells(1.0),
                            top: Dimension::Cells(0.23),
                            bottom: Dimension::Cells(0.23),
                        })
                        .border(BoxDimension::new(Dimension::Pixels(1.)))
                        .border_corners(Some(Corners {
                            top_left: corner(TOP_LEFT_ROUNDED_CORNER),
                            top_right: corner(TOP_RIGHT_ROUNDED_CORNER),
                            bottom_left: corner(BOTTOM_LEFT_ROUNDED_CORNER),
                            bottom_right: corner(BOTTOM_RIGHT_ROUNDED_CORNER),
                        }))
                        .colors(ElementColors {
                            border: BorderColor::new(bg),
                            bg: bg.into(),
                            text: fg.into(),
                        });
                    if active {
                        element
                    } else {
                        let hover = colors.inactive_tab_hover();
                        let bg = hover.bg_color.to_linear();
                        element.hover_colors(Some(ElementColors {
                            border: BorderColor::new(bg),
                            bg: bg.into(),
                            text: hover.fg_color.to_linear().into(),
                        }))
                    }
                }
                TabBarItem::WindowButton(button) => window_button_element(
                    button,
                    self.window_state.contains(window::WindowState::MAXIMIZED),
                    &font,
                    &metrics,
                    &self.config,
                ),
            }
        };

        // The native integrated header needs a bounded layout, rather than
        // floating the status over tabs that were sized against the whole window.
        // Leave the non-native/fallback layout unchanged.
        if self.config.window_decorations.contains(window::WindowDecorations::INTEGRATED_BUTTONS)
            && self.config.integrated_title_button_style == IntegratedTitleButtonStyle::MacOsNative
            && !self.config.tab_bar_at_bottom
        {
            let border = self.get_os_border();
            let width = (self.dimensions.pixel_width as f32
                - (border.left + border.right).get() as f32).max(0.);
            let cell = (metrics.cell_size.width as f32).max(1.);
            let layout = |elem: &Element, available: f32| {
                let available = available.max(0.);
                self.compute_element(
                    &LayoutContext {
                        height: DimensionContext {
                            dpi: self.dimensions.dpi as f32,
                            pixel_max: tab_bar_height,
                            pixel_cell: metrics.cell_size.height as f32,
                        },
                        width: DimensionContext {
                            dpi: self.dimensions.dpi as f32,
                            pixel_max: available,
                            pixel_cell: cell,
                        },
                        bounds: euclid::rect(0., 0., available, tab_bar_height),
                        metrics: &metrics,
                        gl_state: self.render_state.as_ref().unwrap(),
                        zindex: 10,
                    },
                    elem,
                )
            };
            let root = Element::new(&font, ElementContent::Children(vec![]))
                .item_type(UIItemType::TabBar(TabBarItem::None))
                .min_width(Some(Dimension::Pixels(width)))
                .min_height(Some(Dimension::Pixels(tab_bar_height)))
                .colors(bar_colors.clone());
            let mut computed = layout(&root, width)?;
            let mut children = vec![];
            let place = |mut kid: ComputedElement, x: f32| {
                let dx = x - kid.bounds.min_x();
                let dy = (tab_bar_height - kid.bounds.height()) / 2. - kid.bounds.min_y();
                kid.translate(euclid::vec2(dx, dy));
                kid
            };

            // Preserve the established horizontal clearance for traffic lights.
            let mut left = if self.window_state.contains(window::WindowState::FULL_SCREEN) {
                0.5 * cell
            } else {
                90. + 4. * cell
            }.min(width);
            let mut right = width;
            let min_slot = 9. * cell + 2.;
            // Measure actual status text before allocating any tab width.
            // If it cannot fit alongside a compact tab, omit it for that layout.
            if let Some(item) = items.iter().find(|item| matches!(item.item, TabBarItem::RightStatus)) {
                let mut elem = item_to_elem(item);
                elem.padding.right = Dimension::Cells(1.5);
                let kid = layout(&elem, width)?;
                let w = kid.bounds.width();
                if w > 0. && w + cell + min_slot <= right - left {
                    right -= w;
                    children.push(place(kid, right));
                    right -= cell;
                }
            }
            if let Some(item) = items.iter().find(|item| matches!(item.item, TabBarItem::LeftStatus)) {
                let kid = layout(&item_to_elem(item), (right - left).max(0.))?;
                let w = kid.bounds.width();
                if w > 0. && w + cell + min_slot <= right - left {
                    children.push(place(kid, left));
                    left += w + cell;
                }
            }

            // Reserve room for the optional plus button only when it fits.
            let mut new_tab = None;
            if let Some(item) = items.iter().find(|item| matches!(item.item, TabBarItem::NewTabButton)) {
                let kid = layout(&item_to_elem(item), (right - left).max(0.))?;
                let w = kid.bounds.width();
                if w > 0. && w + min_slot <= right - left {
                    right -= w;
                    new_tab = Some((kid, right));
                }
            }
            let tabs: Vec<_> = items.iter().filter(|item| matches!(item.item, TabBarItem::Tab { .. })).collect();
            let active = tabs.iter().position(|item| matches!(item.item, TabBarItem::Tab { active: true, .. })).unwrap_or(0);
            let budget = (right - left).max(0.);
            let capacity = ((budget / min_slot).floor() as usize).max(1);
            let overflow = tabs.len() > capacity;
            // Keep the active tab in the visible range. When there are too
            // many tabs, compact navigation targets select adjacent hidden tabs.
            let visible = if overflow {
                capacity.saturating_sub(2).max(1)
            } else {
                tabs.len()
            }.min(tabs.len());
            let start = active.saturating_sub(visible / 2).min(tabs.len().saturating_sub(visible));
            let end = start + visible;
            let before = overflow && start > 0 && capacity >= 3;
            let after = overflow && end < tabs.len() && capacity >= 3;
            let cycle = overflow && capacity == 2 && !tabs.is_empty();
            let slots = visible + before as usize + after as usize + cycle as usize;
            let slot_width = budget / slots.max(1) as f32;
            let nav = |label: &str, item: &TabEntry| {
                Element::new(&font, ElementContent::Text(label.to_string()))
                    .item_type(UIItemType::TabBar(item.item.clone()))
                    .padding(BoxDimension {
                        left: Dimension::Cells(0.5),
                        right: Dimension::Cells(0.5),
                        ..BoxDimension::default()
                    })
                    .colors(bar_colors.clone())
            };
            let mut elements = vec![];
            if before {
                elements.push(nav("‹", tabs[start - 1]));
            }
            for item in &tabs[start..end] {
                let mut elem = item_to_elem(item);
                if let TabBarItem::Tab { tab_idx, active } = item.item {
                    if self.config.show_close_tab_button_in_tabs {
                        if let ElementContent::Children(kids) = &mut elem.content {
                            kids.push(make_x_button(&font, &metrics, &colors, tab_idx, active));
                        }
                    }
                }
                elements.push(elem);
            }
            if after {
                elements.push(nav("›", tabs[end]));
            }
            if cycle {
                elements.push(nav("›", tabs[(active + 1) % tabs.len()]));
            }
            for mut elem in elements {
                // compute_element's max width excludes the outer margins.
                // Budget both margins and padding so no capsule can encroach
                // on the next tab or the right status. Only place fitting items.
                let margin = elem.margin.left.evaluate_as_pixels(DimensionContext {
                    dpi: self.dimensions.dpi as f32,
                    pixel_max: slot_width,
                    pixel_cell: cell,
                }) + elem.margin.right.evaluate_as_pixels(DimensionContext {
                    dpi: self.dimensions.dpi as f32,
                    pixel_max: slot_width,
                    pixel_cell: cell,
                });
                let available = (slot_width - margin).max(0.);
                if available < 3. * cell {
                    continue;
                }
                elem.max_width = Some(Dimension::Pixels(available));
                let kid = layout(&elem, available)?;
                let w = kid.bounds.width();
                if w > 0. && left + w <= right + 0.01 && w <= slot_width + 0.01 {
                    children.push(place(kid, left));
                    left += w;
                }
            }
            if let Some((kid, x)) = new_tab {
                children.push(place(kid, x));
            }
            // No decorative separator: the same terminal canvas underlies
            // the header and panes. Preserve the full drag/hit-test surface.
            computed.content = ComputedElementContent::Children(children);
            computed.translate(euclid::vec2(border.left.get() as f32, border.top.get() as f32));
            if let Some(window) = self.window.as_ref() {
                window.center_integrated_title_buttons(border.top.get() as f32, tab_bar_height);
            }
            return Ok(computed);
        }

        let num_tabs: f32 = items
            .iter()
            .map(|item| match item.item {
                TabBarItem::NewTabButton | TabBarItem::Tab { .. } => 1.,
                _ => 0.,
            })
            .sum();
        let max_tab_width = ((self.dimensions.pixel_width as f32 / num_tabs)
            - (1.5 * metrics.cell_size.width as f32))
            .max(0.);

        // Reserve space for the native titlebar buttons
        if self
            .config
            .window_decorations
            .contains(::window::WindowDecorations::INTEGRATED_BUTTONS)
            && self.config.integrated_title_button_style == IntegratedTitleButtonStyle::MacOsNative
            && !self.window_state.contains(window::WindowState::FULL_SCREEN)
        {
            left_status.push(
                Element::new(&font, ElementContent::Text("".to_string())).margin(BoxDimension {
                    left: Dimension::Cells(4.0), // FIXME: determine exact width of macos ... buttons
                    right: Dimension::Cells(0.),
                    top: Dimension::Cells(0.),
                    bottom: Dimension::Cells(0.),
                }),
            );
        }

        for item in items {
            match item.item {
                TabBarItem::LeftStatus => left_status.push(item_to_elem(item)),
                TabBarItem::None | TabBarItem::RightStatus => right_eles.push(item_to_elem(item)),
                TabBarItem::WindowButton(_) => {
                    if self.config.integrated_title_button_alignment
                        == IntegratedTitleButtonAlignment::Left
                    {
                        left_eles.push(item_to_elem(item))
                    } else {
                        right_eles.push(item_to_elem(item))
                    }
                }
                TabBarItem::Tab { tab_idx, active } => {
                    let mut elem = item_to_elem(item);
                    elem.max_width = Some(Dimension::Pixels(max_tab_width));
                    elem.content = match elem.content {
                        ElementContent::Text(_) => unreachable!(),
                        ElementContent::Poly { .. } => unreachable!(),
                        ElementContent::Children(mut kids) => {
                            if self.config.show_close_tab_button_in_tabs {
                                kids.push(make_x_button(&font, &metrics, &colors, tab_idx, active));
                            }
                            ElementContent::Children(kids)
                        }
                    };
                    left_eles.push(elem);
                }
                _ => left_eles.push(item_to_elem(item)),
            }
        }

        let mut children = vec![];

        if !left_status.is_empty() {
            children.push(
                Element::new(&font, ElementContent::Children(left_status))
                    .colors(bar_colors.clone()),
            );
        }

        let window_buttons_at_left = self
            .config
            .window_decorations
            .contains(window::WindowDecorations::INTEGRATED_BUTTONS)
            && (self.config.integrated_title_button_alignment
                == IntegratedTitleButtonAlignment::Left
                || self.config.integrated_title_button_style
                    == IntegratedTitleButtonStyle::MacOsNative);

        let left_padding = if window_buttons_at_left {
            if self.config.integrated_title_button_style == IntegratedTitleButtonStyle::MacOsNative
            {
                if !self.window_state.contains(window::WindowState::FULL_SCREEN) {
                    Dimension::Pixels(90.0)
                } else {
                    Dimension::Cells(0.5)
                }
            } else {
                Dimension::Pixels(0.0)
            }
        } else {
            Dimension::Cells(0.5)
        };

        children.push(
            Element::new(&font, ElementContent::Children(left_eles))
                .vertical_align(tab_vertical_alignment)
                .colors(bar_colors.clone())
                .padding(BoxDimension {
                    left: left_padding,
                    right: Dimension::Cells(0.),
                    top: Dimension::Cells(0.),
                    bottom: Dimension::Cells(0.),
                })
                .zindex(1),
        );
        children.push(
            Element::new(&font, ElementContent::Children(right_eles))
                .colors(bar_colors.clone())
                .vertical_align(VerticalAlign::Middle)
                .padding(BoxDimension {
                    right: Dimension::Cells(1.5),
                    ..BoxDimension::default()
                })
                .float(Float::Right),
        );

        let content = ElementContent::Children(children);

        // A faint separator on the content-facing edge, with the reserved
        // height including the separator so hit testing and pane layout agree.
        let mut root_colors = bar_colors;
        let separator = palette.foreground.to_linear().mul_alpha(0.16);
        let mut separator_border = BoxDimension::default();
        if self.config.tab_bar_at_bottom {
            root_colors.border.top = separator;
            separator_border.top = Dimension::Pixels(1.);
        } else {
            root_colors.border.bottom = separator;
            separator_border.bottom = Dimension::Pixels(1.);
        }
        let tabs = Element::new(&font, content)
            .display(DisplayType::Block)
            .item_type(UIItemType::TabBar(TabBarItem::None))
            .min_width(Some(Dimension::Pixels(self.dimensions.pixel_width as f32)))
            .min_height(Some(Dimension::Pixels((tab_bar_height - 1.).max(0.))))
            .border(separator_border)
            .vertical_align(tab_vertical_alignment)
            .colors(root_colors);

        let border = self.get_os_border();

        let mut computed = self.compute_element(
            &LayoutContext {
                height: DimensionContext {
                    dpi: self.dimensions.dpi as f32,
                    pixel_max: self.dimensions.pixel_height as f32,
                    pixel_cell: metrics.cell_size.height as f32,
                },
                width: DimensionContext {
                    dpi: self.dimensions.dpi as f32,
                    pixel_max: self.dimensions.pixel_width as f32,
                    pixel_cell: metrics.cell_size.width as f32,
                },
                bounds: euclid::rect(
                    border.left.get() as f32,
                    0.,
                    self.dimensions.pixel_width as f32 - (border.left + border.right).get() as f32,
                    tab_bar_height,
                ),
                metrics: &metrics,
                gl_state: self.render_state.as_ref().unwrap(),
                zindex: 10,
            },
            &tabs,
        )?;

        computed.translate(euclid::vec2(
            0.,
            if self.config.tab_bar_at_bottom {
                self.dimensions.pixel_height as f32
                    - (computed.bounds.height() + border.bottom.get() as f32)
            } else {
                border.top.get() as f32
            },
        ));

        // This runs when the cached bar layout is rebuilt, not for each glyph/frame.
        if !self.config.tab_bar_at_bottom {
            if let Some(window) = self.window.as_ref() {
                window.center_integrated_title_buttons(border.top.get() as f32, tab_bar_height);
            }
        }

        Ok(computed)
    }

    pub fn paint_fancy_tab_bar(&self) -> anyhow::Result<Vec<UIItem>> {
        let computed = self.fancy_tab_bar.as_ref().ok_or_else(|| {
            anyhow::anyhow!("paint_fancy_tab_bar called but fancy_tab_bar is None")
        })?;
        let ui_items = computed.ui_items();

        let gl_state = self.render_state.as_ref().unwrap();
        self.render_element(&computed, gl_state, None)?;

        Ok(ui_items)
    }
}

fn make_x_button(
    font: &Rc<LoadedFont>,
    metrics: &RenderMetrics,
    colors: &TabBarColors,
    tab_idx: usize,
    active: bool,
) -> Element {
    Element::new(
        &font,
        ElementContent::Poly {
            line_width: metrics.underline_height.max(2),
            poly: SizedPoly {
                poly: X_BUTTON,
                width: Dimension::Pixels(metrics.cell_size.height as f32 / 2.),
                height: Dimension::Pixels(metrics.cell_size.height as f32 / 2.),
            },
        },
    )
    // Ensure that we draw our background over the
    // top of the rest of the tab contents
    .zindex(1)
    .vertical_align(VerticalAlign::Middle)
    .float(Float::Right)
    .item_type(UIItemType::CloseTab(tab_idx))
    .hover_colors({
        let inactive_tab_hover = colors.inactive_tab_hover();
        let active_tab = colors.active_tab();

        Some(ElementColors {
            border: BorderColor::default(),
            bg: (if active {
                inactive_tab_hover.bg_color
            } else {
                active_tab.bg_color
            })
            .to_linear()
            .into(),
            text: (if active {
                inactive_tab_hover.fg_color
            } else {
                active_tab.fg_color
            })
            .to_linear()
            .into(),
        })
    })
    .padding(BoxDimension {
        left: Dimension::Cells(0.25),
        right: Dimension::Cells(0.25),
        top: Dimension::Cells(0.25),
        bottom: Dimension::Cells(0.25),
    })
    .margin(BoxDimension {
        left: Dimension::Cells(0.5),
        right: Dimension::Cells(0.),
        top: Dimension::Cells(0.),
        bottom: Dimension::Cells(0.),
    })
}
