
use std::borrow::ToOwned;
use std::ffi::CStr;

use crate::poppler::sys;

use crate::errors::AppError;
use crate::size::{Size, Region};



#[derive(Debug)]
pub struct Action {
    pub title: Option<String>,
    pub page: usize,
}


pub fn extract_action(action: *const sys::action_t, doc: *const sys::document_t) -> Option<Action> {
    unsafe {
        if (*action).action_type != sys::ACTION_GOTO_DEST {
            return None;
        }

        let dest = (*action).dest;

        if dest.is_null() {
            return None;
        }

        let page = extract_page(dest, doc)?;

        let title = (*action).title;
        let title = if title.is_null() {
            None
        } else {
            CStr::from_ptr(title).to_str().map(ToOwned::to_owned).map_err(|err| {
                puts_error!(AppError::Standard(s!(err)), "at" => "poppler/extract_action")
            }).ok()
        };

        Some(Action {title, page})
    }
}

/**
 * `dest.page` is filled only for explicit destinations.
 * For a named destination (`POPPLER_DEST_NAMED`), the name must be resolved by the document.
 */
unsafe fn extract_page(dest: *const sys::dest_t, doc: *const sys::document_t) -> Option<usize> {
    let page = (*dest).page;
    if 0 < page {
        return Some(page as usize);
    }

    let named_dest = (*dest).named_dest;
    if named_dest.is_null() || doc.is_null() {
        return None;
    }

    /* Poppler >= 0.73 stores `named_dest` as a "bytestring", which differs from the raw name
     * only when the name contains NUL or 0xFF. Such names are not resolved here. */

    let resolved = sys::poppler_document_find_dest(doc, named_dest);
    if resolved.is_null() {
        return None;
    }
    let page = (*resolved).page;
    sys::poppler_dest_free(resolved);

    if 0 < page {
        Some(page as usize)
    } else {
        None
    }
}


pub fn new_region_on(r: &sys::rectangle_t, size: Size) -> Region {
    let (w, h) = (f64!(size.width), f64!(size.height));
    let (x1, x2) = if r.x1 < r.x2 { (r.x1, r.x2 ) } else { (r.x2, r.x1) };
    let (y1, y2) = if r.y1 < r.y2 { (r.y1, r.y2 ) } else { (r.y2, r.y1) };
    Region {
        left: x1 / w,
        top: 1.0 - (y2 / h),
        right: x2 / w,
        bottom: 1.0 - (y1 / h),
    }
}
