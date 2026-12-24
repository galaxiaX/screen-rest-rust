//! Minimal MSAA (IAccessible) server for the custom-drawn panel.
//! UIA falls back to the MSAA proxy when WM_GETOBJECT returns this object for OBJID_CLIENT.

use crate::app::Host;
use crate::model::UiElement;
use std::ffi::c_void;
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Accessibility::{LresultFromObject, NotifyWinEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::OBJID_CLIENT;

pub const ROLE_SYSTEM_WINDOW: i32 = 9;
pub const ROLE_SYSTEM_PUSHBUTTON: i32 = 43;
pub const ROLE_SYSTEM_CHECKBUTTON: i32 = 44;
pub const ROLE_SYSTEM_RADIOBUTTON: i32 = 45;
pub const ROLE_SYSTEM_SLIDER: i32 = 51;

const VT_EMPTY: u16 = 0;
const VT_I4: u16 = 3;
const VT_DISPATCH: u16 = 9;

const S_OK: i32 = 0;
const S_FALSE: i32 = 1;
const E_NOTIMPL: i32 = 0x80004001u32 as i32;
const E_NOINTERFACE: i32 = 0x80004002u32 as i32;
const E_INVALIDARG: i32 = 0x80070057u32 as i32;
const DISP_E_UNKNOWNNAME: i32 = 0x80020006u32 as i32;
const DISP_E_MEMBERNOTFOUND: i32 = 0x80020003u32 as i32;

const OBJID_CLIENT_UIA_ROOT: u32 = 0xFFFFFFE7; // UiaRootObjectId: decline so UIA uses MSAA proxy
const SELFLAG_TAKEFOCUS: i32 = 1;
const SELFLAG_TAKESELECTION: i32 = 2;
const SELFLAG_EXTENDSELECTION: i32 = 4;
const SELFLAG_ADDSELECTION: i32 = 8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variant {
    vt: u16,
    r1: u16,
    r2: u16,
    r3: u16,
    data: [usize; 2],
}

impl Variant {
    fn empty() -> Self {
        Self { vt: VT_EMPTY, r1: 0, r2: 0, r3: 0, data: [0; 2] }
    }
    fn i4(value: i32) -> Self {
        Self { vt: VT_I4, r1: 0, r2: 0, r3: 0, data: [value as i64 as usize, 0] }
    }
    fn dispatch(value: *mut c_void) -> Self {
        Self { vt: VT_DISPATCH, r1: 0, r2: 0, r3: 0, data: [value as usize, 0] }
    }
    fn as_i4(&self) -> i32 {
        self.data[0] as i32
    }
}

#[repr(C)]
pub struct AccObj {
    vtbl: *const AccVtbl,
    refcount: i32,
    host: *mut Host,
    pub(crate) element: Option<UiElement>,
}

pub(crate) unsafe fn element_of(obj: *mut AccObj) -> Option<UiElement> {
    unsafe { if obj.is_null() { None } else { (*obj).element } }
}

type QiFn = unsafe extern "system" fn(*mut AccObj, *const GUID, *mut *mut c_void) -> i32;
type RefFn = unsafe extern "system" fn(*mut AccObj) -> u32;

#[repr(C)]
struct AccVtbl {
    query_interface: QiFn,
    add_ref: RefFn,
    release: RefFn,
    get_type_info_count: unsafe extern "system" fn(*mut AccObj, *mut u32) -> i32,
    get_type_info: unsafe extern "system" fn(*mut AccObj, u32, u32, *mut *mut c_void) -> i32,
    get_ids_of_names: unsafe extern "system" fn(*mut AccObj, *const GUID, *const *const u16, u32, u32, *mut i32) -> i32,
    invoke: unsafe extern "system" fn(*mut AccObj, i32, *const GUID, u32, u16, *const c_void, *mut Variant, *mut c_void, *mut u32) -> i32,
    get_acc_parent: unsafe extern "system" fn(*mut AccObj, *mut *mut c_void) -> i32,
    get_acc_child_count: unsafe extern "system" fn(*mut AccObj, *mut i32) -> i32,
    get_acc_child: unsafe extern "system" fn(*mut AccObj, Variant, *mut *mut c_void) -> i32,
    get_acc_name: unsafe extern "system" fn(*mut AccObj, Variant, *mut *mut u16) -> i32,
    get_acc_value: unsafe extern "system" fn(*mut AccObj, Variant, *mut *mut u16) -> i32,
    get_acc_description: unsafe extern "system" fn(*mut AccObj, Variant, *mut *mut u16) -> i32,
    get_acc_role: unsafe extern "system" fn(*mut AccObj, Variant, *mut Variant) -> i32,
    get_acc_state: unsafe extern "system" fn(*mut AccObj, Variant, *mut Variant) -> i32,
    get_acc_help: unsafe extern "system" fn(*mut AccObj, Variant, *mut *mut u16) -> i32,
    get_acc_help_topic: unsafe extern "system" fn(*mut AccObj, *mut *mut u16, Variant, *mut i32) -> i32,
    get_acc_keyboard_shortcut: unsafe extern "system" fn(*mut AccObj, Variant, *mut *mut u16) -> i32,
    get_acc_focus: unsafe extern "system" fn(*mut AccObj, *mut Variant) -> i32,
    get_acc_selection: unsafe extern "system" fn(*mut AccObj, *mut Variant) -> i32,
    get_acc_default_action: unsafe extern "system" fn(*mut AccObj, Variant, *mut *mut u16) -> i32,
    acc_select: unsafe extern "system" fn(*mut AccObj, i32, Variant) -> i32,
    acc_location: unsafe extern "system" fn(*mut AccObj, *mut i32, *mut i32, *mut i32, *mut i32, Variant) -> i32,
    acc_navigate: unsafe extern "system" fn(*mut AccObj, i32, Variant, *mut Variant) -> i32,
    acc_hit_test: unsafe extern "system" fn(*mut AccObj, i32, i32, *mut Variant) -> i32,
    acc_do_default_action: unsafe extern "system" fn(*mut AccObj, Variant) -> i32,
    put_acc_name: unsafe extern "system" fn(*mut AccObj, Variant, *mut u16) -> i32,
    put_acc_value: unsafe extern "system" fn(*mut AccObj, Variant, *mut u16) -> i32,
}

static ACC_VTBL: AccVtbl = AccVtbl {
    query_interface: acc_query_interface,
    add_ref: acc_add_ref,
    release: acc_release,
    get_type_info_count: acc_get_type_info_count,
    get_type_info: acc_get_type_info,
    get_ids_of_names: acc_get_ids_of_names,
    invoke: acc_invoke,
    get_acc_parent: acc_get_parent,
    get_acc_child_count: acc_get_child_count,
    get_acc_child: acc_get_child,
    get_acc_name: acc_get_name,
    get_acc_value: acc_get_value,
    get_acc_description: acc_get_description,
    get_acc_role: acc_get_role,
    get_acc_state: acc_get_state,
    get_acc_help: acc_get_help,
    get_acc_help_topic: acc_get_help_topic,
    get_acc_keyboard_shortcut: acc_get_keyboard_shortcut,
    get_acc_focus: acc_get_focus,
    get_acc_selection: acc_get_selection,
    get_acc_default_action: acc_get_default_action,
    acc_select: acc_select,
    acc_location: acc_location,
    acc_navigate: acc_navigate,
    acc_hit_test: acc_hit_test,
    acc_do_default_action: acc_do_default_action,
    put_acc_name: acc_put_name,
    put_acc_value: acc_put_value,
};

static IID_IACCESSIBLE: GUID = GUID { data1: 0x618736e0, data2: 0x3c3d, data3: 0x11cf, data4: [0x81, 0x0c, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71] };
static IID_IDISPATCH: GUID = GUID { data1: 0x00020400, data2: 0, data3: 0, data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46] };
static IID_IUNKNOWN: GUID = GUID { data1: 0x00000000, data2: 0, data3: 0, data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46] };

#[link(name = "oleaut32")]
unsafe extern "system" {
    fn SysAllocString(psz: *const u16) -> *mut u16;
}

// Hosts are single-threaded UI objects; COM calls arrive on the UI thread (or are marshalled by
// oleacc). These objects live for the process lifetime, which keeps the ABI simple and safe.
pub fn create_tree(host: *mut Host) -> (*mut AccObj, Vec<*mut AccObj>) {
    let mut elements = vec![
        UiElement::LanguageButton,
        UiElement::CloseButton,
        UiElement::DecreaseDisplay,
        UiElement::Slider,
        UiElement::IncreaseDisplay,
        UiElement::SleepToggle,
        UiElement::SleepDecrease,
        UiElement::SleepIncrease,
        UiElement::LidKeepRunning,
        UiElement::LidSleep,
        UiElement::TurnOffNow,
        UiElement::StartupToggle,
        UiElement::ResetDefaults,
        UiElement::Quit,
    ];
    for i in 0..8 {
        elements.push(UiElement::Preset(i));
    }
    for i in 0..4 {
        elements.push(UiElement::Awake(i));
    }
    for i in 0..13 {
        elements.push(UiElement::LanguageItem(i));
    }
    let root = new_object(host, None);
    let children: Vec<*mut AccObj> = elements.into_iter().map(|el| new_object(host, Some(el))).collect();
    (root, children)
}

fn new_object(host: *mut Host, element: Option<UiElement>) -> *mut AccObj {
    // Immortal reference count: objects are owned by the process, and COM AddRef/Release only
    // adjusts the count without ever freeing memory that Host still points at.
    let obj = Box::new(AccObj { vtbl: &ACC_VTBL, refcount: 1_000_000, host, element });
    Box::into_raw(obj)
}

pub unsafe fn handle_wm_getobject(host_ptr: *mut Host, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    if host_ptr.is_null() { return None; }
    let host = unsafe { &mut *host_ptr };
    let objid = lparam as u32;
    if objid == OBJID_CLIENT_UIA_ROOT {
        return Some(0);
    }
    if objid == OBJID_CLIENT as u32 {
        let root = host.acc_root_ptr();
        if root.is_null() {
            return Some(0);
        }
        let result = unsafe { LresultFromObject(&IID_IACCESSIBLE, wparam, root as *mut c_void) };
        return Some(result);
    }
    None
}

pub fn notify_focus(hwnd: HWND, host: &Host, element: Option<UiElement>) {
    if hwnd.is_null() { return; }
    let child_id = match element {
        Some(el) => host.acc_index_of(el).map(|i| i as i32 + 1).unwrap_or(0),
        None => 0,
    };
    unsafe { NotifyWinEvent(0x8005, hwnd, OBJID_CLIENT, child_id) };
}

fn guid_eq(a: &GUID, b: &GUID) -> bool {
    a.data1 == b.data1 && a.data2 == b.data2 && a.data3 == b.data3 && a.data4 == b.data4
}

unsafe fn alloc_bstr(s: &str) -> *mut u16 {
    let wide: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe { SysAllocString(wide.as_ptr()) }
}

unsafe fn bstr_to_string(ptr: *mut u16) -> String {
    if ptr.is_null() { return String::new(); }
    let mut len = 0usize;
    unsafe {
        while *ptr.add(len) != 0 && len < 4096 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        String::from_utf16_lossy(slice)
    }
}

fn find_child(host: &Host, element: UiElement) -> *mut AccObj {
    host.acc_child_ptr(element)
}

/// Returns Some(element) for a child target, or Some(None) when the target is the root itself.
unsafe fn resolve(obj: &AccObj, var: &Variant) -> Option<Option<UiElement>> {
    let host = unsafe { &*obj.host };
    if let Some(self_el) = obj.element {
        if var.vt == VT_EMPTY {
            return Some(Some(self_el));
        }
        if var.vt == VT_I4 {
            return if var.as_i4() == 0 { Some(Some(self_el)) } else { None };
        }
        if var.vt == VT_DISPATCH {
            let ptr = var.data[0] as *const AccObj;
            if ptr.is_null() { return None; }
            let other = unsafe { &*ptr };
            return if other.element == Some(self_el) || other.element.is_none() { Some(Some(self_el)) } else { None };
        }
        return None;
    }
    // Root object target resolution.
    if var.vt == VT_EMPTY {
        return Some(None);
    }
    if var.vt == VT_I4 {
        let id = var.as_i4();
        if id == 0 { return Some(None); }
        if id > 0 {
            return host.acc_elements().get((id - 1) as usize).copied().map(Some);
        }
        return None;
    }
    if var.vt == VT_DISPATCH {
        let ptr = var.data[0] as *const AccObj;
        if ptr.is_null() { return None; }
        let other = unsafe { &*ptr };
        if other.element.is_none() { return Some(None); }
        if host.acc_elements().iter().any(|e| Some(*e) == other.element) {
            return Some(other.element);
        }
    }
    None
}

unsafe extern "system" fn acc_query_interface(obj: *mut AccObj, riid: *const GUID, ppv: *mut *mut c_void) -> i32 {
    unsafe {
        if obj.is_null() || riid.is_null() || ppv.is_null() {
            return E_INVALIDARG;
        }
        let iid = &*riid;
        if guid_eq(iid, &IID_IUNKNOWN) || guid_eq(iid, &IID_IDISPATCH) || guid_eq(iid, &IID_IACCESSIBLE) {
            (*obj).refcount += 1;
            *ppv = obj as *mut c_void;
            S_OK
        } else {
            *ppv = std::ptr::null_mut();
            E_NOINTERFACE
        }
    }
}

unsafe extern "system" fn acc_add_ref(obj: *mut AccObj) -> u32 {
    unsafe {
        if obj.is_null() { return 0; }
        (*obj).refcount += 1;
        (*obj).refcount as u32
    }
}

unsafe extern "system" fn acc_release(obj: *mut AccObj) -> u32 {
    unsafe {
        if obj.is_null() { return 0; }
        if (*obj).refcount > 1_000_000 {
            (*obj).refcount -= 1;
        }
        (*obj).refcount as u32
    }
}

unsafe extern "system" fn acc_get_type_info_count(_obj: *mut AccObj, count: *mut u32) -> i32 {
    unsafe {
        if !count.is_null() { *count = 0; }
    }
    S_OK
}

unsafe extern "system" fn acc_get_type_info(_obj: *mut AccObj, _ti: u32, _lcid: u32, _out: *mut *mut c_void) -> i32 {
    E_NOTIMPL
}

unsafe extern "system" fn acc_get_ids_of_names(_obj: *mut AccObj, _riid: *const GUID, _names: *const *const u16, _count: u32, _lcid: u32, _ids: *mut i32) -> i32 {
    DISP_E_UNKNOWNNAME
}

unsafe extern "system" fn acc_invoke(_obj: *mut AccObj, _id: i32, _riid: *const GUID, _lcid: u32, _flags: u16, _params: *const c_void, _result: *mut Variant, _excep: *mut c_void, _arg_err: *mut u32) -> i32 {
    DISP_E_MEMBERNOTFOUND
}

unsafe extern "system" fn acc_get_parent(obj: *mut AccObj, parent: *mut *mut c_void) -> i32 {
    unsafe {
        if obj.is_null() || parent.is_null() { return E_INVALIDARG; }
        let o = &*obj;
        if let Some(_) = o.element {
            let host = &*o.host;
            let root = host.acc_root_ptr();
            if root.is_null() {
                *parent = std::ptr::null_mut();
                return S_FALSE;
            }
            (*root).refcount += 1;
            *parent = root as *mut c_void;
            S_OK
        } else {
            *parent = std::ptr::null_mut();
            S_FALSE
        }
    }
}

unsafe extern "system" fn acc_get_child_count(obj: *mut AccObj, count: *mut i32) -> i32 {
    unsafe {
        if obj.is_null() || count.is_null() { return E_INVALIDARG; }
        let o = &*obj;
        if o.element.is_some() {
            *count = 0;
        } else {
            let host = &*o.host;
            *count = host.acc_elements().len() as i32;
        }
        S_OK
    }
}

unsafe extern "system" fn acc_get_child(obj: *mut AccObj, var_child: Variant, ppdisp: *mut *mut c_void) -> i32 {
    unsafe {
        if obj.is_null() || ppdisp.is_null() { return E_INVALIDARG; }
        *ppdisp = std::ptr::null_mut();
        let o = &*obj;
        if o.element.is_some() {
            return S_FALSE;
        }
        if var_child.vt == VT_I4 {
            let id = var_child.as_i4();
            if id <= 0 {
                return S_FALSE;
            }
            let host = &*o.host;
            let elements = host.acc_elements();
            if let Some(el) = elements.get((id - 1) as usize).copied() {
                let child = find_child(host, el);
                if !child.is_null() {
                    (*child).refcount += 1;
                    *ppdisp = child as *mut c_void;
                    return S_OK;
                }
            }
        }
        S_FALSE
    }
}

fn resolve_el<'a>(obj: &'a AccObj, var: &Variant) -> Option<Option<UiElement>> {
    unsafe { resolve(obj, var) }
}

unsafe extern "system" fn acc_get_name(obj: *mut AccObj, var_child: Variant, name: *mut *mut u16) -> i32 {
    unsafe {
        if obj.is_null() || name.is_null() { return E_INVALIDARG; }
        *name = std::ptr::null_mut();
        let o = &*obj;
        let Some(target) = resolve_el(o, &var_child) else { return S_FALSE; };
        let host = &*o.host;
        let text = host.acc_name(target);
        *name = alloc_bstr(&text);
        if (*name).is_null() { return E_OUTOFMEMORY; }
        S_OK
    }
}

const E_OUTOFMEMORY: i32 = 0x8007000Eu32 as i32;

unsafe extern "system" fn acc_get_value(obj: *mut AccObj, var_child: Variant, value: *mut *mut u16) -> i32 {
    unsafe {
        if obj.is_null() || value.is_null() { return E_INVALIDARG; }
        *value = std::ptr::null_mut();
        let o = &*obj;
        let Some(target) = resolve_el(o, &var_child) else { return S_FALSE; };
        let host = &*o.host;
        let Some(el) = target else { return S_FALSE; };
        let Some(text) = host.acc_value(el) else { return S_FALSE; };
        *value = alloc_bstr(&text);
        if (*value).is_null() { E_OUTOFMEMORY } else { S_OK }
    }
}

unsafe extern "system" fn acc_get_description(obj: *mut AccObj, var_child: Variant, desc: *mut *mut u16) -> i32 {
    unsafe {
        if !desc.is_null() { *desc = std::ptr::null_mut(); }
        let _ = (obj, var_child);
    }
    S_FALSE
}

unsafe extern "system" fn acc_get_role(obj: *mut AccObj, var_child: Variant, role: *mut Variant) -> i32 {
    unsafe {
        if obj.is_null() || role.is_null() { return E_INVALIDARG; }
        let o = &*obj;
        let Some(target) = resolve_el(o, &var_child) else {
            *role = Variant::empty();
            return S_FALSE;
        };
        let host = &*o.host;
        let element = target.or(o.element);
        *role = Variant::i4(host.acc_role(element));
        S_OK
    }
}

unsafe extern "system" fn acc_get_state(obj: *mut AccObj, var_child: Variant, state: *mut Variant) -> i32 {
    unsafe {
        if obj.is_null() || state.is_null() { return E_INVALIDARG; }
        let o = &*obj;
        let Some(target) = resolve_el(o, &var_child) else {
            *state = Variant::empty();
            return S_FALSE;
        };
        let host = &*o.host;
        let element = target.or(o.element);
        *state = Variant::i4(host.acc_state(element) as i32);
        S_OK
    }
}

unsafe extern "system" fn acc_get_help(obj: *mut AccObj, var_child: Variant, help: *mut *mut u16) -> i32 {
    unsafe {
        if !help.is_null() { *help = std::ptr::null_mut(); }
        let _ = (obj, var_child);
    }
    S_FALSE
}

unsafe extern "system" fn acc_get_help_topic(obj: *mut AccObj, file: *mut *mut u16, _var: Variant, topic: *mut i32) -> i32 {
    unsafe {
        let _ = obj;
        if !file.is_null() { *file = std::ptr::null_mut(); }
        if !topic.is_null() { *topic = 0; }
    }
    S_FALSE
}

unsafe extern "system" fn acc_get_keyboard_shortcut(obj: *mut AccObj, var_child: Variant, shortcut: *mut *mut u16) -> i32 {
    unsafe {
        if !shortcut.is_null() { *shortcut = std::ptr::null_mut(); }
        let _ = (obj, var_child);
    }
    S_FALSE
}

unsafe fn write_focused(obj: &AccObj, out: *mut Variant) -> i32 {
    unsafe {
        if out.is_null() { return E_INVALIDARG; }
        *out = Variant::empty();
        let host = &*obj.host;
        let focused = host.acc_focused();
        if let Some(el) = focused {
            if let Some(self_el) = obj.element {
                if self_el == el {
                    *out = Variant::i4(0);
                    return S_OK;
                }
                return S_FALSE;
            }
            if host.acc_elements().iter().any(|e| *e == el) {
                let child = find_child(host, el);
                if !child.is_null() {
                    (*child).refcount += 1;
                    *out = Variant::dispatch(child as *mut c_void);
                    return S_OK;
                }
            }
        }
        S_FALSE
    }
}

unsafe extern "system" fn acc_get_focus(obj: *mut AccObj, out: *mut Variant) -> i32 {
    unsafe {
        if obj.is_null() { return E_INVALIDARG; }
        write_focused(&*obj, out)
    }
}

unsafe extern "system" fn acc_get_selection(obj: *mut AccObj, out: *mut Variant) -> i32 {
    unsafe {
        if obj.is_null() { return E_INVALIDARG; }
        write_focused(&*obj, out)
    }
}

unsafe extern "system" fn acc_get_default_action(obj: *mut AccObj, var_child: Variant, action: *mut *mut u16) -> i32 {
    unsafe {
        if obj.is_null() || action.is_null() { return E_INVALIDARG; }
        *action = std::ptr::null_mut();
        let o = &*obj;
        let Some(target) = resolve_el(o, &var_child) else { return S_FALSE; };
        let Some(el) = target.or(o.element) else { return S_FALSE; };
        let host = &*o.host;
        let text = host.acc_default_action(Some(el));
        *action = alloc_bstr(text);
        if (*action).is_null() { E_OUTOFMEMORY } else { S_OK }
    }
}

unsafe extern "system" fn acc_select(obj: *mut AccObj, flags: i32, var_child: Variant) -> i32 {
    unsafe {
        if obj.is_null() { return E_INVALIDARG; }
        let o = &*obj;
        let Some(target) = resolve_el(o, &var_child) else { return S_FALSE; };
        let Some(el) = target else { return S_FALSE; };
        let host = &mut *o.host;
        if flags & (SELFLAG_TAKEFOCUS | SELFLAG_TAKESELECTION) != 0 {
            host.acc_focus(el);
        }
        if flags & (SELFLAG_TAKESELECTION | SELFLAG_ADDSELECTION | SELFLAG_EXTENDSELECTION) != 0 {
            host.acc_select(el);
        }
        S_OK
    }
}

unsafe extern "system" fn acc_location(obj: *mut AccObj, left: *mut i32, top: *mut i32, width: *mut i32, height: *mut i32, var_child: Variant) -> i32 {
    unsafe {
        if obj.is_null() { return E_INVALIDARG; }
        let o = &*obj;
        let Some(target) = resolve_el(o, &var_child) else { return S_FALSE; };
        let host = &*o.host;
        let (x, y, w, h) = host.acc_bounds(target.or(o.element));
        if !left.is_null() { *left = x; }
        if !top.is_null() { *top = y; }
        if !width.is_null() { *width = w; }
        if !height.is_null() { *height = h; }
        S_OK
    }
}

unsafe fn set_child_variant(obj: &AccObj, out: *mut Variant, element: Option<UiElement>) {
    unsafe {
        if out.is_null() { return; }
        *out = Variant::empty();
        let Some(el) = element else { return; };
        let host = &*obj.host;
        let child = find_child(host, el);
        if !child.is_null() {
            (*child).refcount += 1;
            *out = Variant::dispatch(child as *mut c_void);
        }
    }
}

unsafe extern "system" fn acc_navigate(obj: *mut AccObj, nav_dir: i32, _var_start: Variant, out: *mut Variant) -> i32 {
    unsafe {
        if obj.is_null() || out.is_null() { return E_INVALIDARG; }
        *out = Variant::empty();
        let o = &*obj;
        let host = &*o.host;
        let elements = host.acc_elements();
        if elements.is_empty() { return S_FALSE; }
        match o.element {
            None => {
                match nav_dir {
                    2 | 5 | 7 => { set_child_variant(o, out, Some(elements[0])); S_OK }
                    1 | 6 | 8 => { set_child_variant(o, out, Some(elements[elements.len() - 1])); S_OK }
                    _ => S_FALSE,
                }
            }
            Some(el) => {
                let Some(index) = elements.iter().position(|e| *e == el) else { return S_FALSE; };
                match nav_dir {
                    1 => {
                        let root = host.acc_root_ptr();
                        if !root.is_null() {
                            (*root).refcount += 1;
                            *out = Variant::dispatch(root as *mut c_void);
                            S_OK
                        } else { S_FALSE }
                    }
                    5 => {
                        if index + 1 < elements.len() {
                            set_child_variant(o, out, Some(elements[index + 1]));
                            S_OK
                        } else { S_FALSE }
                    }
                    6 => {
                        if index > 0 {
                            set_child_variant(o, out, Some(elements[index - 1]));
                            S_OK
                        } else { S_FALSE }
                    }
                    _ => S_FALSE,
                }
            }
        }
    }
}

unsafe extern "system" fn acc_hit_test(obj: *mut AccObj, x: i32, y: i32, out: *mut Variant) -> i32 {
    unsafe {
        if obj.is_null() || out.is_null() { return E_INVALIDARG; }
        *out = Variant::empty();
        let o = &*obj;
        let host = &*o.host;
        let hit = host.acc_hit_test(x, y);
        if hit < 0 { return S_FALSE; }
        if let Some(self_el) = o.element {
            if hit == host.acc_index_of(self_el).map(|i| i as i32 + 1).unwrap_or(-1) {
                *out = Variant::i4(0);
                return S_OK;
            }
            return S_FALSE;
        }
        if hit == 0 {
            *out = Variant::i4(0);
            return S_OK;
        }
        let elements = host.acc_elements();
        if let Some(el) = elements.get((hit - 1) as usize).copied() {
            let child = find_child(host, el);
            if !child.is_null() {
                (*child).refcount += 1;
                *out = Variant::dispatch(child as *mut c_void);
                return S_OK;
            }
        }
        S_FALSE
    }
}

unsafe extern "system" fn acc_do_default_action(obj: *mut AccObj, var_child: Variant) -> i32 {
    unsafe {
        if obj.is_null() { return E_INVALIDARG; }
        let o = &*obj;
        let Some(target) = resolve_el(o, &var_child) else { return S_FALSE; };
        let Some(el) = target else { return S_FALSE; };
        let host = &mut *o.host;
        host.acc_activate(el);
        S_OK
    }
}

unsafe extern "system" fn acc_put_name(_obj: *mut AccObj, _var: Variant, _name: *mut u16) -> i32 {
    E_NOTIMPL
}

unsafe extern "system" fn acc_put_value(obj: *mut AccObj, var_child: Variant, value: *mut u16) -> i32 {
    unsafe {
        if obj.is_null() { return E_INVALIDARG; }
        let o = &*obj;
        let Some(target) = resolve_el(o, &var_child) else { return S_FALSE; };
        let Some(el) = target.or(o.element) else { return S_FALSE; };
        if el != UiElement::Slider { return S_FALSE; }
        let text = bstr_to_string(value);
        if let Ok(minutes) = text.trim().parse::<i32>() {
            let host = &mut *o.host;
            host.acc_set_slider(minutes);
            S_OK
        } else {
            E_INVALIDARG
        }
    }
}
