// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 dongthan

//! Which of the two privacy permissions the key tap needs are granted.

use core_foundation::base::TCFType;
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::CFDictionary;
use core_foundation::string::{CFString, CFStringRef};
use core_foundation::dictionary::CFDictionaryRef;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    static kAXTrustedCheckOptionPrompt: CFStringRef;
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> bool;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightListenEventAccess() -> bool;
    fn CGRequestListenEventAccess() -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permissions {
    /// Accessibility ("Trợ năng"): lets the tap rewrite and post key events.
    pub accessibility: bool,
    /// Input Monitoring ("Giám sát đầu vào"): lets the tap see key events.
    pub input_monitoring: bool,
}

impl Permissions {
    pub fn check() -> Self {
        // SAFETY: plain status queries with no arguments.
        unsafe {
            Self {
                accessibility: AXIsProcessTrusted(),
                input_monitoring: CGPreflightListenEventAccess(),
            }
        }
    }

    pub fn all(self) -> bool {
        self.accessibility && self.input_monitoring
    }

    pub fn missing_count(self) -> usize {
        usize::from(!self.accessibility) + usize::from(!self.input_monitoring)
    }

    /// Ask macOS to show its permission prompts, which also lists the app in Settings.
    pub fn request(self) {
        // SAFETY: the options dictionary and its key outlive the call.
        unsafe {
            if !self.accessibility {
                let key = CFString::wrap_under_get_rule(kAXTrustedCheckOptionPrompt);
                let options = CFDictionary::from_CFType_pairs(&[(
                    key.as_CFType(),
                    CFBoolean::true_value().as_CFType(),
                )]);
                AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef());
            }
            if !self.input_monitoring {
                CGRequestListenEventAccess();
            }
        }
    }
}
