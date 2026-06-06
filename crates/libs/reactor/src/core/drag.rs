#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DragOperation {
    None,
    Copy,
    Move,
    Link,
}

pub struct DroppedItem {
    pub path: String,
    pub name: String,
    pub is_folder: bool,
}

pub struct DragContext {
    pub has_text: bool,
    pub has_html: bool,
    pub has_rtf: bool,
    pub has_bitmap: bool,
    pub has_storage_items: bool,
    pub has_uri: bool,
    pub has_web_link: bool,
    pub has_application_link: bool,
    pub has_user_activity_json: bool,
    pub caption: Option<String>,
    pub glyph_visible: Option<bool>,
    pub content_visible: Option<bool>,
    pub(crate) get_text_fn: Option<Box<dyn Fn() -> Option<String>>>,
    pub(crate) get_storage_items_fn: Option<Box<dyn Fn() -> Vec<DroppedItem>>>,
}

impl DragContext {
    pub fn get_text(&self) -> Option<String> {
        self.get_text_fn.as_ref().and_then(|f| f())
    }

    pub fn get_storage_items(&self) -> Vec<DroppedItem> {
        self.get_storage_items_fn
            .as_ref()
            .map_or_else(Vec::new, |f| f())
    }
}

crate::impl_rc_fn_wrapper! {
    pub struct DragAcceptCallback(dyn Fn(&mut DragContext) -> DragOperation);
}

impl DragAcceptCallback {
    pub fn call(&self, ctx: &mut DragContext) -> DragOperation {
        (self.inner)(ctx)
    }
}

crate::impl_rc_fn_wrapper! {
    pub struct DragCallback(dyn Fn(&DragContext));
}

impl DragCallback {
    pub fn call(&self, ctx: &DragContext) {
        (self.inner)(ctx);
    }
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct DragHandlers {
    pub on_drag_enter: Option<DragAcceptCallback>,
    pub on_drag_leave: Option<DragCallback>,
    pub on_drag_open: Option<DragAcceptCallback>,
    pub on_drag_drop: Option<DragAcceptCallback>,
}

impl DragHandlers {
    pub fn is_empty(&self) -> bool {
        self.on_drag_enter.is_none()
            && self.on_drag_leave.is_none()
            && self.on_drag_open.is_none()
            && self.on_drag_drop.is_none()
    }
}
