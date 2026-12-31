//! Linux implementation using evdev for direct input device access.

use crate::input_handler::{Error, KeyCode};
use evdev::{self, AttributeSet};
use std::ffi::{CStr, OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Read};
use std::os::fd::FromRawFd;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

const DEVICES: &str = "/dev/input";

/// Linux-specific input handler backend
pub struct InputHandlerBackend {
    devices: Mutex<Devices>,
}

impl InputHandlerBackend {
    /// Creates a new input handler backend.
    pub fn new() -> Result<Self, Error> {
        let mut devices = Devices {
            open: Vec::new(),
            watch: watch_devices().ok(),
        };
        let permission_denied = devices.open_all().map_err(|_| Error::NoKeyboard)?;

        // Some devices with keys, like game controllers, are usually readable
        // without the permission keyboards need, so it takes a keyboard to know
        // that keys can be read
        let has_keyboard = devices.open.iter().any(|(_, device)| {
            device
                .supported_keys()
                .is_some_and(|keys| keys.contains(evdev::KeyCode::KEY_A))
        });
        if !has_keyboard && permission_denied {
            return Err(Error::PermissionDenied);
        }
        if devices.open.is_empty() {
            return Err(Error::NoKeyboard);
        }
        Ok(InputHandlerBackend {
            devices: Mutex::new(devices),
        })
    }

    /// Reads the state of every key on every device.
    pub fn snapshot(&self) -> SnapshotBackend {
        let mut devices = self.devices.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            let states = devices.read();
            if !devices.update() {
                return SnapshotBackend { states };
            }
        }
    }

    /// Checks if a specific key is currently pressed.
    ///
    /// # Arguments
    ///
    /// * `key` - The key code to check
    ///
    /// # Returns
    ///
    /// `true` if the key is currently pressed, `false` otherwise.
    pub fn is_pressed(&self, key: KeyCode) -> bool {
        self.snapshot().is_pressed(key)
    }

    fn to_evdev_code(key: KeyCode) -> u16 {
        use evdev::KeyCode as EvKeyCode;
        match key {
            KeyCode::KeyReserved => EvKeyCode::KEY_RESERVED.code(),
            KeyCode::KeyEsc => EvKeyCode::KEY_ESC.code(),
            KeyCode::Key1 => EvKeyCode::KEY_1.code(),
            KeyCode::Key2 => EvKeyCode::KEY_2.code(),
            KeyCode::Key3 => EvKeyCode::KEY_3.code(),
            KeyCode::Key4 => EvKeyCode::KEY_4.code(),
            KeyCode::Key5 => EvKeyCode::KEY_5.code(),
            KeyCode::Key6 => EvKeyCode::KEY_6.code(),
            KeyCode::Key7 => EvKeyCode::KEY_7.code(),
            KeyCode::Key8 => EvKeyCode::KEY_8.code(),
            KeyCode::Key9 => EvKeyCode::KEY_9.code(),
            KeyCode::Key0 => EvKeyCode::KEY_0.code(),
            KeyCode::KeyMinus => EvKeyCode::KEY_MINUS.code(),
            KeyCode::KeyEqual => EvKeyCode::KEY_EQUAL.code(),
            KeyCode::KeyBackspace => EvKeyCode::KEY_BACKSPACE.code(),
            KeyCode::KeyTab => EvKeyCode::KEY_TAB.code(),
            KeyCode::KeyQ => EvKeyCode::KEY_Q.code(),
            KeyCode::KeyW => EvKeyCode::KEY_W.code(),
            KeyCode::KeyE => EvKeyCode::KEY_E.code(),
            KeyCode::KeyR => EvKeyCode::KEY_R.code(),
            KeyCode::KeyT => EvKeyCode::KEY_T.code(),
            KeyCode::KeyY => EvKeyCode::KEY_Y.code(),
            KeyCode::KeyU => EvKeyCode::KEY_U.code(),
            KeyCode::KeyI => EvKeyCode::KEY_I.code(),
            KeyCode::KeyO => EvKeyCode::KEY_O.code(),
            KeyCode::KeyP => EvKeyCode::KEY_P.code(),
            KeyCode::KeyLeftBrace => EvKeyCode::KEY_LEFTBRACE.code(),
            KeyCode::KeyRightBrace => EvKeyCode::KEY_RIGHTBRACE.code(),
            KeyCode::KeyEnter => EvKeyCode::KEY_ENTER.code(),
            KeyCode::KeyLeftCtrl => EvKeyCode::KEY_LEFTCTRL.code(),
            KeyCode::KeyA => EvKeyCode::KEY_A.code(),
            KeyCode::KeyS => EvKeyCode::KEY_S.code(),
            KeyCode::KeyD => EvKeyCode::KEY_D.code(),
            KeyCode::KeyF => EvKeyCode::KEY_F.code(),
            KeyCode::KeyG => EvKeyCode::KEY_G.code(),
            KeyCode::KeyH => EvKeyCode::KEY_H.code(),
            KeyCode::KeyJ => EvKeyCode::KEY_J.code(),
            KeyCode::KeyK => EvKeyCode::KEY_K.code(),
            KeyCode::KeyL => EvKeyCode::KEY_L.code(),
            KeyCode::KeySemicolon => EvKeyCode::KEY_SEMICOLON.code(),
            KeyCode::KeyApostrophe => EvKeyCode::KEY_APOSTROPHE.code(),
            KeyCode::KeyGrave => EvKeyCode::KEY_GRAVE.code(),
            KeyCode::KeyLeftShift => EvKeyCode::KEY_LEFTSHIFT.code(),
            KeyCode::KeyBackslash => EvKeyCode::KEY_BACKSLASH.code(),
            KeyCode::KeyZ => EvKeyCode::KEY_Z.code(),
            KeyCode::KeyX => EvKeyCode::KEY_X.code(),
            KeyCode::KeyC => EvKeyCode::KEY_C.code(),
            KeyCode::KeyV => EvKeyCode::KEY_V.code(),
            KeyCode::KeyB => EvKeyCode::KEY_B.code(),
            KeyCode::KeyN => EvKeyCode::KEY_N.code(),
            KeyCode::KeyM => EvKeyCode::KEY_M.code(),
            KeyCode::KeyComma => EvKeyCode::KEY_COMMA.code(),
            KeyCode::KeyDot => EvKeyCode::KEY_DOT.code(),
            KeyCode::KeySlash => EvKeyCode::KEY_SLASH.code(),
            KeyCode::KeyRightShift => EvKeyCode::KEY_RIGHTSHIFT.code(),
            KeyCode::KeyKpAsterisk => EvKeyCode::KEY_KPASTERISK.code(),
            KeyCode::KeyLeftAlt => EvKeyCode::KEY_LEFTALT.code(),
            KeyCode::KeySpace => EvKeyCode::KEY_SPACE.code(),
            KeyCode::KeyCapslock => EvKeyCode::KEY_CAPSLOCK.code(),
            KeyCode::KeyF1 => EvKeyCode::KEY_F1.code(),
            KeyCode::KeyF2 => EvKeyCode::KEY_F2.code(),
            KeyCode::KeyF3 => EvKeyCode::KEY_F3.code(),
            KeyCode::KeyF4 => EvKeyCode::KEY_F4.code(),
            KeyCode::KeyF5 => EvKeyCode::KEY_F5.code(),
            KeyCode::KeyF6 => EvKeyCode::KEY_F6.code(),
            KeyCode::KeyF7 => EvKeyCode::KEY_F7.code(),
            KeyCode::KeyF8 => EvKeyCode::KEY_F8.code(),
            KeyCode::KeyF9 => EvKeyCode::KEY_F9.code(),
            KeyCode::KeyF10 => EvKeyCode::KEY_F10.code(),
            KeyCode::KeyNumLock => EvKeyCode::KEY_NUMLOCK.code(),
            KeyCode::KeyScrollLock => EvKeyCode::KEY_SCROLLLOCK.code(),
            KeyCode::KeyKp7 => EvKeyCode::KEY_KP7.code(),
            KeyCode::KeyKp8 => EvKeyCode::KEY_KP8.code(),
            KeyCode::KeyKp9 => EvKeyCode::KEY_KP9.code(),
            KeyCode::KeyKpminus => EvKeyCode::KEY_KPMINUS.code(),
            KeyCode::KeyKp4 => EvKeyCode::KEY_KP4.code(),
            KeyCode::KeyKp5 => EvKeyCode::KEY_KP5.code(),
            KeyCode::KeyKp6 => EvKeyCode::KEY_KP6.code(),
            KeyCode::KeyKpplus => EvKeyCode::KEY_KPPLUS.code(),
            KeyCode::KeyKp1 => EvKeyCode::KEY_KP1.code(),
            KeyCode::KeyKp2 => EvKeyCode::KEY_KP2.code(),
            KeyCode::KeyKp3 => EvKeyCode::KEY_KP3.code(),
            KeyCode::KeyKp0 => EvKeyCode::KEY_KP0.code(),
            KeyCode::KeyKpdot => EvKeyCode::KEY_KPDOT.code(),
            KeyCode::KeyZenkakuhankaku => EvKeyCode::KEY_ZENKAKUHANKAKU.code(),
            KeyCode::Key102nd => EvKeyCode::KEY_102ND.code(),
            KeyCode::KeyF11 => EvKeyCode::KEY_F11.code(),
            KeyCode::KeyF12 => EvKeyCode::KEY_F12.code(),
            KeyCode::KeyRo => EvKeyCode::KEY_RO.code(),
            KeyCode::KeyKatakana => EvKeyCode::KEY_KATAKANA.code(),
            KeyCode::KeyHiragana => EvKeyCode::KEY_HIRAGANA.code(),
            KeyCode::KeyHenkan => EvKeyCode::KEY_HENKAN.code(),
            KeyCode::KeyKatakanahiragana => EvKeyCode::KEY_KATAKANAHIRAGANA.code(),
            KeyCode::KeyMuhenkan => EvKeyCode::KEY_MUHENKAN.code(),
            KeyCode::KeyKpjpcomma => EvKeyCode::KEY_KPJPCOMMA.code(),
            KeyCode::KeyKpenter => EvKeyCode::KEY_KPENTER.code(),
            KeyCode::KeyRightCtrl => EvKeyCode::KEY_RIGHTCTRL.code(),
            KeyCode::KeyKpslash => EvKeyCode::KEY_KPSLASH.code(),
            KeyCode::KeySysRq => EvKeyCode::KEY_SYSRQ.code(),
            KeyCode::KeyRightAlt => EvKeyCode::KEY_RIGHTALT.code(),
            KeyCode::KeyLinefeed => EvKeyCode::KEY_LINEFEED.code(),
            KeyCode::KeyHome => EvKeyCode::KEY_HOME.code(),
            KeyCode::KeyUp => EvKeyCode::KEY_UP.code(),
            KeyCode::KeyPageUp => EvKeyCode::KEY_PAGEUP.code(),
            KeyCode::KeyLeft => EvKeyCode::KEY_LEFT.code(),
            KeyCode::KeyRight => EvKeyCode::KEY_RIGHT.code(),
            KeyCode::KeyEnd => EvKeyCode::KEY_END.code(),
            KeyCode::KeyDown => EvKeyCode::KEY_DOWN.code(),
            KeyCode::KeyPageDown => EvKeyCode::KEY_PAGEDOWN.code(),
            KeyCode::KeyInsert => EvKeyCode::KEY_INSERT.code(),
            KeyCode::KeyDelete => EvKeyCode::KEY_DELETE.code(),
            KeyCode::KeyMacro => EvKeyCode::KEY_MACRO.code(),
            KeyCode::KeyMute => EvKeyCode::KEY_MUTE.code(),
            KeyCode::KeyMinInteresting => 113,
            KeyCode::KeyVolumeDown => EvKeyCode::KEY_VOLUMEDOWN.code(),
            KeyCode::KeyVolumeUp => EvKeyCode::KEY_VOLUMEUP.code(),
            KeyCode::KeyPower => EvKeyCode::KEY_POWER.code(),
            KeyCode::KeyKpequal => EvKeyCode::KEY_KPEQUAL.code(),
            KeyCode::KeyKpplusminus => EvKeyCode::KEY_KPPLUSMINUS.code(),
            KeyCode::KeyPause => EvKeyCode::KEY_PAUSE.code(),
            KeyCode::KeyScale => EvKeyCode::KEY_SCALE.code(),
            KeyCode::KeyKpcomma => EvKeyCode::KEY_KPCOMMA.code(),
            KeyCode::KeyHangeul => EvKeyCode::KEY_HANGEUL.code(),
            KeyCode::KeyHanguel => 122,
            KeyCode::KeyHanja => EvKeyCode::KEY_HANJA.code(),
            KeyCode::KeyYen => EvKeyCode::KEY_YEN.code(),
            KeyCode::KeyLeftmeta => EvKeyCode::KEY_LEFTMETA.code(),
            KeyCode::KeyRightmeta => EvKeyCode::KEY_RIGHTMETA.code(),
            KeyCode::KeyCompose => EvKeyCode::KEY_COMPOSE.code(),
            KeyCode::KeyStop => EvKeyCode::KEY_STOP.code(),
            KeyCode::KeyAgain => EvKeyCode::KEY_AGAIN.code(),
            KeyCode::KeyProps => EvKeyCode::KEY_PROPS.code(),
            KeyCode::KeyUndo => EvKeyCode::KEY_UNDO.code(),
            KeyCode::KeyFront => EvKeyCode::KEY_FRONT.code(),
            KeyCode::KeyCopy => EvKeyCode::KEY_COPY.code(),
            KeyCode::KeyOpen => EvKeyCode::KEY_OPEN.code(),
            KeyCode::KeyPaste => EvKeyCode::KEY_PASTE.code(),
            KeyCode::KeyFind => EvKeyCode::KEY_FIND.code(),
            KeyCode::KeyCut => EvKeyCode::KEY_CUT.code(),
            KeyCode::KeyHelp => EvKeyCode::KEY_HELP.code(),
            KeyCode::KeyMenu => EvKeyCode::KEY_MENU.code(),
            KeyCode::KeyCalc => EvKeyCode::KEY_CALC.code(),
            KeyCode::KeySetup => EvKeyCode::KEY_SETUP.code(),
            KeyCode::KeySleep => EvKeyCode::KEY_SLEEP.code(),
            KeyCode::KeyWakeup => EvKeyCode::KEY_WAKEUP.code(),
            KeyCode::KeyFile => EvKeyCode::KEY_FILE.code(),
            KeyCode::KeySendfile => EvKeyCode::KEY_SENDFILE.code(),
            KeyCode::KeyDeletefile => EvKeyCode::KEY_DELETEFILE.code(),
            KeyCode::KeyXfer => EvKeyCode::KEY_XFER.code(),
            KeyCode::KeyProg1 => EvKeyCode::KEY_PROG1.code(),
            KeyCode::KeyProg2 => EvKeyCode::KEY_PROG2.code(),
            KeyCode::KeyWww => EvKeyCode::KEY_WWW.code(),
            KeyCode::KeyMsdos => EvKeyCode::KEY_MSDOS.code(),
            KeyCode::KeyCoffee => EvKeyCode::KEY_COFFEE.code(),
            KeyCode::KeyScreenlock => 152,
            KeyCode::KeyRotateDisplay => EvKeyCode::KEY_ROTATE_DISPLAY.code(),
            KeyCode::KeyDirection => EvKeyCode::KEY_DIRECTION.code(),
            KeyCode::KeyCyclewindows => EvKeyCode::KEY_CYCLEWINDOWS.code(),
            KeyCode::KeyMail => EvKeyCode::KEY_MAIL.code(),
            KeyCode::KeyBookmarks => EvKeyCode::KEY_BOOKMARKS.code(),
            KeyCode::KeyComputer => EvKeyCode::KEY_COMPUTER.code(),
            KeyCode::KeyBack => EvKeyCode::KEY_BACK.code(),
            KeyCode::KeyForward => EvKeyCode::KEY_FORWARD.code(),
            KeyCode::KeyClosecd => EvKeyCode::KEY_CLOSECD.code(),
            KeyCode::KeyEjectcd => EvKeyCode::KEY_EJECTCD.code(),
            KeyCode::KeyEjectclosecd => EvKeyCode::KEY_EJECTCLOSECD.code(),
            KeyCode::KeyNextsong => EvKeyCode::KEY_NEXTSONG.code(),
            KeyCode::KeyPlayPause => EvKeyCode::KEY_PLAYPAUSE.code(),
            KeyCode::KeyPrevioussong => EvKeyCode::KEY_PREVIOUSSONG.code(),
            KeyCode::KeyStopcd => EvKeyCode::KEY_STOPCD.code(),
            KeyCode::KeyRecord => EvKeyCode::KEY_RECORD.code(),
            KeyCode::KeyRewind => EvKeyCode::KEY_REWIND.code(),
            KeyCode::KeyPhone => EvKeyCode::KEY_PHONE.code(),
            KeyCode::KeyIso => EvKeyCode::KEY_ISO.code(),
            KeyCode::KeyConfig => EvKeyCode::KEY_CONFIG.code(),
            KeyCode::KeyHomepage => EvKeyCode::KEY_HOMEPAGE.code(),
            KeyCode::KeyRefresh => EvKeyCode::KEY_REFRESH.code(),
            KeyCode::KeyExit => EvKeyCode::KEY_EXIT.code(),
            KeyCode::KeyMove => EvKeyCode::KEY_MOVE.code(),
            KeyCode::KeyEdit => EvKeyCode::KEY_EDIT.code(),
            KeyCode::KeyScrollup => EvKeyCode::KEY_SCROLLUP.code(),
            KeyCode::KeyScrolldown => EvKeyCode::KEY_SCROLLDOWN.code(),
            KeyCode::KeyKpleftparen => EvKeyCode::KEY_KPLEFTPAREN.code(),
            KeyCode::KeyKprightparen => EvKeyCode::KEY_KPRIGHTPAREN.code(),
            KeyCode::KeyNew => EvKeyCode::KEY_NEW.code(),
            KeyCode::KeyRedo => EvKeyCode::KEY_REDO.code(),
            KeyCode::KeyF13 => EvKeyCode::KEY_F13.code(),
            KeyCode::KeyF14 => EvKeyCode::KEY_F14.code(),
            KeyCode::KeyF15 => EvKeyCode::KEY_F15.code(),
            KeyCode::KeyF16 => EvKeyCode::KEY_F16.code(),
            KeyCode::KeyF17 => EvKeyCode::KEY_F17.code(),
            KeyCode::KeyF18 => EvKeyCode::KEY_F18.code(),
            KeyCode::KeyF19 => EvKeyCode::KEY_F19.code(),
            KeyCode::KeyF20 => EvKeyCode::KEY_F20.code(),
            KeyCode::KeyF21 => EvKeyCode::KEY_F21.code(),
            KeyCode::KeyF22 => EvKeyCode::KEY_F22.code(),
            KeyCode::KeyF23 => EvKeyCode::KEY_F23.code(),
            KeyCode::KeyF24 => EvKeyCode::KEY_F24.code(),
            KeyCode::KeyPlaycd => EvKeyCode::KEY_PLAYCD.code(),
            KeyCode::KeyPausecd => EvKeyCode::KEY_PAUSECD.code(),
            KeyCode::KeyProg3 => EvKeyCode::KEY_PROG3.code(),
            KeyCode::KeyProg4 => EvKeyCode::KEY_PROG4.code(),
            KeyCode::KeyAllApplications => 204,
            KeyCode::KeyDashboard => EvKeyCode::KEY_DASHBOARD.code(),
            KeyCode::KeySuspend => EvKeyCode::KEY_SUSPEND.code(),
            KeyCode::KeyClose => EvKeyCode::KEY_CLOSE.code(),
            KeyCode::KeyPlay => EvKeyCode::KEY_PLAY.code(),
            KeyCode::KeyFastForward => EvKeyCode::KEY_FASTFORWARD.code(),
            KeyCode::KeyBassboost => EvKeyCode::KEY_BASSBOOST.code(),
            KeyCode::KeyPrint => EvKeyCode::KEY_PRINT.code(),
            KeyCode::KeyHp => EvKeyCode::KEY_HP.code(),
            KeyCode::KeyCamera => EvKeyCode::KEY_CAMERA.code(),
            KeyCode::KeySound => EvKeyCode::KEY_SOUND.code(),
            KeyCode::KeyQuestion => EvKeyCode::KEY_QUESTION.code(),
            KeyCode::KeyEmail => EvKeyCode::KEY_EMAIL.code(),
            KeyCode::KeyChat => EvKeyCode::KEY_CHAT.code(),
            KeyCode::KeySearch => EvKeyCode::KEY_SEARCH.code(),
            KeyCode::KeyConnect => EvKeyCode::KEY_CONNECT.code(),
            KeyCode::KeyFinance => EvKeyCode::KEY_FINANCE.code(),
            KeyCode::KeySport => EvKeyCode::KEY_SPORT.code(),
            KeyCode::KeyShop => EvKeyCode::KEY_SHOP.code(),
            KeyCode::KeyAlterase => EvKeyCode::KEY_ALTERASE.code(),
            KeyCode::KeyCancel => EvKeyCode::KEY_CANCEL.code(),
            KeyCode::KeyBrightnessDown => EvKeyCode::KEY_BRIGHTNESSDOWN.code(),
            KeyCode::KeyBrightnessUp => EvKeyCode::KEY_BRIGHTNESSUP.code(),
            KeyCode::KeyMedia => EvKeyCode::KEY_MEDIA.code(),
            KeyCode::KeySwitchvideomode => EvKeyCode::KEY_SWITCHVIDEOMODE.code(),
            KeyCode::KeyKbdIllumToggle => EvKeyCode::KEY_KBDILLUMTOGGLE.code(),
            KeyCode::KeyKbdIllumDown => EvKeyCode::KEY_KBDILLUMDOWN.code(),
            KeyCode::KeyKbdIllumUp => EvKeyCode::KEY_KBDILLUMUP.code(),
            KeyCode::KeySend => EvKeyCode::KEY_SEND.code(),
            KeyCode::KeyReply => EvKeyCode::KEY_REPLY.code(),
            KeyCode::KeyForwardmail => EvKeyCode::KEY_FORWARDMAIL.code(),
            KeyCode::KeySave => EvKeyCode::KEY_SAVE.code(),
            KeyCode::KeyDocuments => EvKeyCode::KEY_DOCUMENTS.code(),
            KeyCode::KeyBattery => EvKeyCode::KEY_BATTERY.code(),
            KeyCode::KeyBluetooth => EvKeyCode::KEY_BLUETOOTH.code(),
            KeyCode::KeyWlan => EvKeyCode::KEY_WLAN.code(),
            KeyCode::KeyUwb => EvKeyCode::KEY_UWB.code(),
            KeyCode::KeyUnknown => EvKeyCode::KEY_UNKNOWN.code(),
            KeyCode::KeyVideoNext => EvKeyCode::KEY_VIDEO_NEXT.code(),
            KeyCode::KeyVideoPrev => EvKeyCode::KEY_VIDEO_PREV.code(),
            KeyCode::KeyBrightnessCycle => EvKeyCode::KEY_BRIGHTNESS_CYCLE.code(),
            KeyCode::KeyBrightnessAuto => EvKeyCode::KEY_BRIGHTNESS_AUTO.code(),
            KeyCode::KeyBrightnessZero => 244,
            KeyCode::KeyDisplayOff => EvKeyCode::KEY_DISPLAY_OFF.code(),
            KeyCode::KeyWwan => EvKeyCode::KEY_WWAN.code(),
            KeyCode::KeyWimax => 246,
            KeyCode::KeyRfkill => EvKeyCode::KEY_RFKILL.code(),
            KeyCode::KeyMicmute => EvKeyCode::KEY_MICMUTE.code(),
            KeyCode::BtnMisc => 256,
            KeyCode::Btn0 => EvKeyCode::BTN_0.code(),
            KeyCode::Btn1 => EvKeyCode::BTN_1.code(),
            KeyCode::Btn2 => EvKeyCode::BTN_2.code(),
            KeyCode::Btn3 => EvKeyCode::BTN_3.code(),
            KeyCode::Btn4 => EvKeyCode::BTN_4.code(),
            KeyCode::Btn5 => EvKeyCode::BTN_5.code(),
            KeyCode::Btn6 => EvKeyCode::BTN_6.code(),
            KeyCode::Btn7 => EvKeyCode::BTN_7.code(),
            KeyCode::Btn8 => EvKeyCode::BTN_8.code(),
            KeyCode::Btn9 => EvKeyCode::BTN_9.code(),
            KeyCode::BtnMouse => 272,
            KeyCode::BtnLeft => EvKeyCode::BTN_LEFT.code(),
            KeyCode::BtnRight => EvKeyCode::BTN_RIGHT.code(),
            KeyCode::BtnMiddle => EvKeyCode::BTN_MIDDLE.code(),
            KeyCode::BtnSide => EvKeyCode::BTN_SIDE.code(),
            KeyCode::BtnExtra => EvKeyCode::BTN_EXTRA.code(),
            KeyCode::BtnForward => EvKeyCode::BTN_FORWARD.code(),
            KeyCode::BtnBack => EvKeyCode::BTN_BACK.code(),
            KeyCode::BtnTask => EvKeyCode::BTN_TASK.code(),
            KeyCode::BtnJoystick => 288,
            KeyCode::BtnTrigger => EvKeyCode::BTN_TRIGGER.code(),
            KeyCode::BtnThumb => EvKeyCode::BTN_THUMB.code(),
            KeyCode::BtnThumb2 => EvKeyCode::BTN_THUMB2.code(),
            KeyCode::BtnTop => EvKeyCode::BTN_TOP.code(),
            KeyCode::BtnTop2 => EvKeyCode::BTN_TOP2.code(),
            KeyCode::BtnPinkie => EvKeyCode::BTN_PINKIE.code(),
            KeyCode::BtnBase => EvKeyCode::BTN_BASE.code(),
            KeyCode::BtnBase2 => EvKeyCode::BTN_BASE2.code(),
            KeyCode::BtnBase3 => EvKeyCode::BTN_BASE3.code(),
            KeyCode::BtnBase4 => EvKeyCode::BTN_BASE4.code(),
            KeyCode::BtnBase5 => EvKeyCode::BTN_BASE5.code(),
            KeyCode::BtnBase6 => EvKeyCode::BTN_BASE6.code(),
            KeyCode::BtnDead => EvKeyCode::BTN_DEAD.code(),
            KeyCode::BtnGamepad => 304,
            KeyCode::BtnSouth => EvKeyCode::BTN_SOUTH.code(),
            KeyCode::BtnA => 304,
            KeyCode::BtnEast => EvKeyCode::BTN_EAST.code(),
            KeyCode::BtnB => 305,
            KeyCode::BtnC => EvKeyCode::BTN_C.code(),
            KeyCode::BtnNorth => EvKeyCode::BTN_NORTH.code(),
            KeyCode::BtnX => 307,
            KeyCode::BtnWest => EvKeyCode::BTN_WEST.code(),
            KeyCode::BtnY => 308,
            KeyCode::BtnZ => EvKeyCode::BTN_Z.code(),
            KeyCode::BtnTl => EvKeyCode::BTN_TL.code(),
            KeyCode::BtnTr => EvKeyCode::BTN_TR.code(),
            KeyCode::BtnTl2 => EvKeyCode::BTN_TL2.code(),
            KeyCode::BtnTr2 => EvKeyCode::BTN_TR2.code(),
            KeyCode::BtnSelect => EvKeyCode::BTN_SELECT.code(),
            KeyCode::BtnStart => EvKeyCode::BTN_START.code(),
            KeyCode::BtnMode => EvKeyCode::BTN_MODE.code(),
            KeyCode::BtnThumbl => EvKeyCode::BTN_THUMBL.code(),
            KeyCode::BtnThumbr => EvKeyCode::BTN_THUMBR.code(),
            KeyCode::BtnDigi => 320,
            KeyCode::BtnToolPen => EvKeyCode::BTN_TOOL_PEN.code(),
            KeyCode::BtnToolRubber => EvKeyCode::BTN_TOOL_RUBBER.code(),
            KeyCode::BtnToolBrush => EvKeyCode::BTN_TOOL_BRUSH.code(),
            KeyCode::BtnToolPencil => EvKeyCode::BTN_TOOL_PENCIL.code(),
            KeyCode::BtnToolAirbrush => EvKeyCode::BTN_TOOL_AIRBRUSH.code(),
            KeyCode::BtnToolFinger => EvKeyCode::BTN_TOOL_FINGER.code(),
            KeyCode::BtnToolMouse => EvKeyCode::BTN_TOOL_MOUSE.code(),
            KeyCode::BtnToolLens => EvKeyCode::BTN_TOOL_LENS.code(),
            KeyCode::BtnToolQuinttap => EvKeyCode::BTN_TOOL_QUINTTAP.code(),
            KeyCode::BtnStylus3 => 329,
            KeyCode::BtnTouch => EvKeyCode::BTN_TOUCH.code(),
            KeyCode::BtnStylus => EvKeyCode::BTN_STYLUS.code(),
            KeyCode::BtnStylus2 => EvKeyCode::BTN_STYLUS2.code(),
            KeyCode::BtnToolDoubletap => EvKeyCode::BTN_TOOL_DOUBLETAP.code(),
            KeyCode::BtnToolTripletap => EvKeyCode::BTN_TOOL_TRIPLETAP.code(),
            KeyCode::BtnToolQuadtap => EvKeyCode::BTN_TOOL_QUADTAP.code(),
            KeyCode::BtnWheel => 336,
            KeyCode::BtnGearDown => EvKeyCode::BTN_GEAR_DOWN.code(),
            KeyCode::BtnGearUp => EvKeyCode::BTN_GEAR_UP.code(),
            KeyCode::KeyOk => EvKeyCode::KEY_OK.code(),
            KeyCode::KeySelect => EvKeyCode::KEY_SELECT.code(),
            KeyCode::KeyGoto => EvKeyCode::KEY_GOTO.code(),
            KeyCode::KeyClear => EvKeyCode::KEY_CLEAR.code(),
            KeyCode::KeyPower2 => EvKeyCode::KEY_POWER2.code(),
            KeyCode::KeyOption => EvKeyCode::KEY_OPTION.code(),
            KeyCode::KeyInfo => EvKeyCode::KEY_INFO.code(),
            KeyCode::KeyTime => EvKeyCode::KEY_TIME.code(),
            KeyCode::KeyVendor => EvKeyCode::KEY_VENDOR.code(),
            KeyCode::KeyArchive => EvKeyCode::KEY_ARCHIVE.code(),
            KeyCode::KeyProgram => EvKeyCode::KEY_PROGRAM.code(),
            KeyCode::KeyChannel => EvKeyCode::KEY_CHANNEL.code(),
            KeyCode::KeyFavorites => EvKeyCode::KEY_FAVORITES.code(),
            KeyCode::KeyEpg => EvKeyCode::KEY_EPG.code(),
            KeyCode::KeyPvr => EvKeyCode::KEY_PVR.code(),
            KeyCode::KeyMhp => EvKeyCode::KEY_MHP.code(),
            KeyCode::KeyLanguage => EvKeyCode::KEY_LANGUAGE.code(),
            KeyCode::KeyTitle => EvKeyCode::KEY_TITLE.code(),
            KeyCode::KeySubtitle => EvKeyCode::KEY_SUBTITLE.code(),
            KeyCode::KeyAngle => EvKeyCode::KEY_ANGLE.code(),
            KeyCode::KeyFullScreen => EvKeyCode::KEY_FULL_SCREEN.code(),
            KeyCode::KeyZoom => EvKeyCode::KEY_ZOOM.code(),
            KeyCode::KeyMode => EvKeyCode::KEY_MODE.code(),
            KeyCode::KeyKeyboard => EvKeyCode::KEY_KEYBOARD.code(),
            KeyCode::KeyAspectRatio => 375,
            KeyCode::KeyScreen => EvKeyCode::KEY_SCREEN.code(),
            KeyCode::KeyPc => EvKeyCode::KEY_PC.code(),
            KeyCode::KeyTv => EvKeyCode::KEY_TV.code(),
            KeyCode::KeyTv2 => EvKeyCode::KEY_TV2.code(),
            KeyCode::KeyVcr => EvKeyCode::KEY_VCR.code(),
            KeyCode::KeyVcr2 => EvKeyCode::KEY_VCR2.code(),
            KeyCode::KeySat => EvKeyCode::KEY_SAT.code(),
            KeyCode::KeySat2 => EvKeyCode::KEY_SAT2.code(),
            KeyCode::KeyCd => EvKeyCode::KEY_CD.code(),
            KeyCode::KeyTape => EvKeyCode::KEY_TAPE.code(),
            KeyCode::KeyRadio => EvKeyCode::KEY_RADIO.code(),
            KeyCode::KeyTuner => EvKeyCode::KEY_TUNER.code(),
            KeyCode::KeyPlayer => EvKeyCode::KEY_PLAYER.code(),
            KeyCode::KeyText => EvKeyCode::KEY_TEXT.code(),
            KeyCode::KeyDvd => EvKeyCode::KEY_DVD.code(),
            KeyCode::KeyAux => EvKeyCode::KEY_AUX.code(),
            KeyCode::KeyMp3 => EvKeyCode::KEY_MP3.code(),
            KeyCode::KeyAudio => EvKeyCode::KEY_AUDIO.code(),
            KeyCode::KeyVideo => EvKeyCode::KEY_VIDEO.code(),
            KeyCode::KeyDirectory => EvKeyCode::KEY_DIRECTORY.code(),
            KeyCode::KeyList => EvKeyCode::KEY_LIST.code(),
            KeyCode::KeyMemo => EvKeyCode::KEY_MEMO.code(),
            KeyCode::KeyCalendar => EvKeyCode::KEY_CALENDAR.code(),
            KeyCode::KeyRed => EvKeyCode::KEY_RED.code(),
            KeyCode::KeyGreen => EvKeyCode::KEY_GREEN.code(),
            KeyCode::KeyYellow => EvKeyCode::KEY_YELLOW.code(),
            KeyCode::KeyBlue => EvKeyCode::KEY_BLUE.code(),
            KeyCode::KeyChannelup => EvKeyCode::KEY_CHANNELUP.code(),
            KeyCode::KeyChanneldown => EvKeyCode::KEY_CHANNELDOWN.code(),
            KeyCode::KeyFirst => EvKeyCode::KEY_FIRST.code(),
            KeyCode::KeyLast => EvKeyCode::KEY_LAST.code(),
            KeyCode::KeyAb => EvKeyCode::KEY_AB.code(),
            KeyCode::KeyNext => EvKeyCode::KEY_NEXT.code(),
            KeyCode::KeyRestart => EvKeyCode::KEY_RESTART.code(),
            KeyCode::KeySlow => EvKeyCode::KEY_SLOW.code(),
            KeyCode::KeyShuffle => EvKeyCode::KEY_SHUFFLE.code(),
            KeyCode::KeyBreak => EvKeyCode::KEY_BREAK.code(),
            KeyCode::KeyPrevious => EvKeyCode::KEY_PREVIOUS.code(),
            KeyCode::KeyDigits => EvKeyCode::KEY_DIGITS.code(),
            KeyCode::KeyTeen => EvKeyCode::KEY_TEEN.code(),
            KeyCode::KeyTwen => EvKeyCode::KEY_TWEN.code(),
            KeyCode::KeyVideophone => EvKeyCode::KEY_VIDEOPHONE.code(),
            KeyCode::KeyGames => EvKeyCode::KEY_GAMES.code(),
            KeyCode::KeyZoomin => EvKeyCode::KEY_ZOOMIN.code(),
            KeyCode::KeyZoomout => EvKeyCode::KEY_ZOOMOUT.code(),
            KeyCode::KeyZoomreset => EvKeyCode::KEY_ZOOMRESET.code(),
            KeyCode::KeyWordprocessor => EvKeyCode::KEY_WORDPROCESSOR.code(),
            KeyCode::KeyEditor => EvKeyCode::KEY_EDITOR.code(),
            KeyCode::KeySpreadsheet => EvKeyCode::KEY_SPREADSHEET.code(),
            KeyCode::KeyGraphicseditor => EvKeyCode::KEY_GRAPHICSEDITOR.code(),
            KeyCode::KeyPresentation => EvKeyCode::KEY_PRESENTATION.code(),
            KeyCode::KeyDatabase => EvKeyCode::KEY_DATABASE.code(),
            KeyCode::KeyNews => EvKeyCode::KEY_NEWS.code(),
            KeyCode::KeyVoicemail => EvKeyCode::KEY_VOICEMAIL.code(),
            KeyCode::KeyAddressbook => EvKeyCode::KEY_ADDRESSBOOK.code(),
            KeyCode::KeyMessenger => EvKeyCode::KEY_MESSENGER.code(),
            KeyCode::KeyDisplaytoggle => EvKeyCode::KEY_DISPLAYTOGGLE.code(),
            KeyCode::KeyBrightnessToggle => 431,
            KeyCode::KeySpellcheck => EvKeyCode::KEY_SPELLCHECK.code(),
            KeyCode::KeyLogoff => EvKeyCode::KEY_LOGOFF.code(),
            KeyCode::KeyDollar => EvKeyCode::KEY_DOLLAR.code(),
            KeyCode::KeyEuro => EvKeyCode::KEY_EURO.code(),
            KeyCode::KeyFrameback => EvKeyCode::KEY_FRAMEBACK.code(),
            KeyCode::KeyFrameforward => EvKeyCode::KEY_FRAMEFORWARD.code(),
            KeyCode::KeyContextMenu => EvKeyCode::KEY_CONTEXT_MENU.code(),
            KeyCode::KeyMediaRepeat => EvKeyCode::KEY_MEDIA_REPEAT.code(),
            KeyCode::Key10channelsup => EvKeyCode::KEY_10CHANNELSUP.code(),
            KeyCode::Key10channelsdown => EvKeyCode::KEY_10CHANNELSDOWN.code(),
            KeyCode::KeyImages => EvKeyCode::KEY_IMAGES.code(),
            KeyCode::KeyNotificationCenter => 444,
            KeyCode::KeyPickupPhone => EvKeyCode::KEY_PICKUP_PHONE.code(),
            KeyCode::KeyHangupPhone => EvKeyCode::KEY_HANGUP_PHONE.code(),
            KeyCode::KeyLinkPhone => 447,
            KeyCode::KeyDelEol => EvKeyCode::KEY_DEL_EOL.code(),
            KeyCode::KeyDelEos => EvKeyCode::KEY_DEL_EOS.code(),
            KeyCode::KeyInsLine => EvKeyCode::KEY_INS_LINE.code(),
            KeyCode::KeyDelLine => EvKeyCode::KEY_DEL_LINE.code(),
            KeyCode::KeyFn => EvKeyCode::KEY_FN.code(),
            KeyCode::KeyFnEsc => EvKeyCode::KEY_FN_ESC.code(),
            KeyCode::KeyFnF1 => EvKeyCode::KEY_FN_F1.code(),
            KeyCode::KeyFnF2 => EvKeyCode::KEY_FN_F2.code(),
            KeyCode::KeyFnF3 => EvKeyCode::KEY_FN_F3.code(),
            KeyCode::KeyFnF4 => EvKeyCode::KEY_FN_F4.code(),
            KeyCode::KeyFnF5 => EvKeyCode::KEY_FN_F5.code(),
            KeyCode::KeyFnF6 => EvKeyCode::KEY_FN_F6.code(),
            KeyCode::KeyFnF7 => EvKeyCode::KEY_FN_F7.code(),
            KeyCode::KeyFnF8 => EvKeyCode::KEY_FN_F8.code(),
            KeyCode::KeyFnF9 => EvKeyCode::KEY_FN_F9.code(),
            KeyCode::KeyFnF10 => EvKeyCode::KEY_FN_F10.code(),
            KeyCode::KeyFnF11 => EvKeyCode::KEY_FN_F11.code(),
            KeyCode::KeyFnF12 => EvKeyCode::KEY_FN_F12.code(),
            KeyCode::KeyFn1 => EvKeyCode::KEY_FN_1.code(),
            KeyCode::KeyFn2 => EvKeyCode::KEY_FN_2.code(),
            KeyCode::KeyFnD => EvKeyCode::KEY_FN_D.code(),
            KeyCode::KeyFnE => EvKeyCode::KEY_FN_E.code(),
            KeyCode::KeyFnF => EvKeyCode::KEY_FN_F.code(),
            KeyCode::KeyFnS => EvKeyCode::KEY_FN_S.code(),
            KeyCode::KeyFnB => EvKeyCode::KEY_FN_B.code(),
            KeyCode::KeyFnRightShift => 485,
            KeyCode::KeyBrlDot1 => EvKeyCode::KEY_BRL_DOT1.code(),
            KeyCode::KeyBrlDot2 => EvKeyCode::KEY_BRL_DOT2.code(),
            KeyCode::KeyBrlDot3 => EvKeyCode::KEY_BRL_DOT3.code(),
            KeyCode::KeyBrlDot4 => EvKeyCode::KEY_BRL_DOT4.code(),
            KeyCode::KeyBrlDot5 => EvKeyCode::KEY_BRL_DOT5.code(),
            KeyCode::KeyBrlDot6 => EvKeyCode::KEY_BRL_DOT6.code(),
            KeyCode::KeyBrlDot7 => EvKeyCode::KEY_BRL_DOT7.code(),
            KeyCode::KeyBrlDot8 => EvKeyCode::KEY_BRL_DOT8.code(),
            KeyCode::KeyBrlDot9 => EvKeyCode::KEY_BRL_DOT9.code(),
            KeyCode::KeyBrlDot10 => EvKeyCode::KEY_BRL_DOT10.code(),
            KeyCode::KeyNumeric0 => EvKeyCode::KEY_NUMERIC_0.code(),
            KeyCode::KeyNumeric1 => EvKeyCode::KEY_NUMERIC_1.code(),
            KeyCode::KeyNumeric2 => EvKeyCode::KEY_NUMERIC_2.code(),
            KeyCode::KeyNumeric3 => EvKeyCode::KEY_NUMERIC_3.code(),
            KeyCode::KeyNumeric4 => EvKeyCode::KEY_NUMERIC_4.code(),
            KeyCode::KeyNumeric5 => EvKeyCode::KEY_NUMERIC_5.code(),
            KeyCode::KeyNumeric6 => EvKeyCode::KEY_NUMERIC_6.code(),
            KeyCode::KeyNumeric7 => EvKeyCode::KEY_NUMERIC_7.code(),
            KeyCode::KeyNumeric8 => EvKeyCode::KEY_NUMERIC_8.code(),
            KeyCode::KeyNumeric9 => EvKeyCode::KEY_NUMERIC_9.code(),
            KeyCode::KeyNumericStar => EvKeyCode::KEY_NUMERIC_STAR.code(),
            KeyCode::KeyNumericPound => EvKeyCode::KEY_NUMERIC_POUND.code(),
            KeyCode::KeyNumericA => EvKeyCode::KEY_NUMERIC_A.code(),
            KeyCode::KeyNumericB => EvKeyCode::KEY_NUMERIC_B.code(),
            KeyCode::KeyNumericC => EvKeyCode::KEY_NUMERIC_C.code(),
            KeyCode::KeyNumericD => EvKeyCode::KEY_NUMERIC_D.code(),
            KeyCode::KeyCameraFocus => EvKeyCode::KEY_CAMERA_FOCUS.code(),
            KeyCode::KeyWpsButton => EvKeyCode::KEY_WPS_BUTTON.code(),
            KeyCode::KeyTouchpadToggle => EvKeyCode::KEY_TOUCHPAD_TOGGLE.code(),
            KeyCode::KeyTouchpadOn => EvKeyCode::KEY_TOUCHPAD_ON.code(),
            KeyCode::KeyTouchpadOff => EvKeyCode::KEY_TOUCHPAD_OFF.code(),
            KeyCode::KeyCameraZoomin => EvKeyCode::KEY_CAMERA_ZOOMIN.code(),
            KeyCode::KeyCameraZoomout => EvKeyCode::KEY_CAMERA_ZOOMOUT.code(),
            KeyCode::KeyCameraUp => EvKeyCode::KEY_CAMERA_UP.code(),
            KeyCode::KeyCameraDown => EvKeyCode::KEY_CAMERA_DOWN.code(),
            KeyCode::KeyCameraLeft => EvKeyCode::KEY_CAMERA_LEFT.code(),
            KeyCode::KeyCameraRight => EvKeyCode::KEY_CAMERA_RIGHT.code(),
            KeyCode::KeyAttendantOn => EvKeyCode::KEY_ATTENDANT_ON.code(),
            KeyCode::KeyAttendantOff => EvKeyCode::KEY_ATTENDANT_OFF.code(),
            KeyCode::KeyAttendantToggle => EvKeyCode::KEY_ATTENDANT_TOGGLE.code(),
            KeyCode::KeyLightsToggle => EvKeyCode::KEY_LIGHTS_TOGGLE.code(),
            KeyCode::BtnDpadUp => EvKeyCode::BTN_DPAD_UP.code(),
            KeyCode::BtnDpadDown => EvKeyCode::BTN_DPAD_DOWN.code(),
            KeyCode::BtnDpadLeft => EvKeyCode::BTN_DPAD_LEFT.code(),
            KeyCode::BtnDpadRight => EvKeyCode::BTN_DPAD_RIGHT.code(),
            KeyCode::BtnGripl => 548,
            KeyCode::BtnGripr => 549,
            KeyCode::BtnGripl2 => 550,
            KeyCode::BtnGripr2 => 551,
            KeyCode::KeyAlsToggle => EvKeyCode::KEY_ALS_TOGGLE.code(),
            KeyCode::KeyRotateLockToggle => 561,
            KeyCode::KeyRefreshRateToggle => 562,
            KeyCode::KeyButtonconfig => EvKeyCode::KEY_BUTTONCONFIG.code(),
            KeyCode::KeyTaskmanager => EvKeyCode::KEY_TASKMANAGER.code(),
            KeyCode::KeyJournal => EvKeyCode::KEY_JOURNAL.code(),
            KeyCode::KeyControlpanel => EvKeyCode::KEY_CONTROLPANEL.code(),
            KeyCode::KeyAppselect => EvKeyCode::KEY_APPSELECT.code(),
            KeyCode::KeyScreensaver => EvKeyCode::KEY_SCREENSAVER.code(),
            KeyCode::KeyVoicecommand => EvKeyCode::KEY_VOICECOMMAND.code(),
            KeyCode::KeyAssistant => EvKeyCode::KEY_ASSISTANT.code(),
            KeyCode::KeyKbdLayoutNext => EvKeyCode::KEY_KBD_LAYOUT_NEXT.code(),
            KeyCode::KeyEmojiPicker => 585,
            KeyCode::KeyDictate => 586,
            KeyCode::KeyCameraAccessEnable => 587,
            KeyCode::KeyCameraAccessDisable => 588,
            KeyCode::KeyCameraAccessToggle => 589,
            KeyCode::KeyAccessibility => 590,
            KeyCode::KeyDoNotDisturb => 591,
            KeyCode::KeyBrightnessMin => EvKeyCode::KEY_BRIGHTNESS_MIN.code(),
            KeyCode::KeyBrightnessMax => EvKeyCode::KEY_BRIGHTNESS_MAX.code(),
            KeyCode::KeyEprivacyScreenOn => 594,
            KeyCode::KeyEprivacyScreenOff => 595,
            KeyCode::KeyActionOnSelection => 596,
            KeyCode::KeyContextualInsert => 597,
            KeyCode::KeyContextualQuery => 598,
            KeyCode::KeyKbdinputassistPrev => EvKeyCode::KEY_KBDINPUTASSIST_PREV.code(),
            KeyCode::KeyKbdinputassistNext => EvKeyCode::KEY_KBDINPUTASSIST_NEXT.code(),
            KeyCode::KeyKbdinputassistPrevgroup => EvKeyCode::KEY_KBDINPUTASSIST_PREVGROUP.code(),
            KeyCode::KeyKbdinputassistNextgroup => EvKeyCode::KEY_KBDINPUTASSIST_NEXTGROUP.code(),
            KeyCode::KeyKbdinputassistAccept => EvKeyCode::KEY_KBDINPUTASSIST_ACCEPT.code(),
            KeyCode::KeyKbdinputassistCancel => EvKeyCode::KEY_KBDINPUTASSIST_CANCEL.code(),
            KeyCode::KeyRightUp => EvKeyCode::KEY_RIGHT_UP.code(),
            KeyCode::KeyRightDown => EvKeyCode::KEY_RIGHT_DOWN.code(),
            KeyCode::KeyLeftUp => EvKeyCode::KEY_LEFT_UP.code(),
            KeyCode::KeyLeftDown => EvKeyCode::KEY_LEFT_DOWN.code(),
            KeyCode::KeyRootMenu => EvKeyCode::KEY_ROOT_MENU.code(),
            KeyCode::KeyMediaTopMenu => EvKeyCode::KEY_MEDIA_TOP_MENU.code(),
            KeyCode::KeyNumeric11 => EvKeyCode::KEY_NUMERIC_11.code(),
            KeyCode::KeyNumeric12 => EvKeyCode::KEY_NUMERIC_12.code(),
            KeyCode::KeyAudioDesc => EvKeyCode::KEY_AUDIO_DESC.code(),
            KeyCode::Key3dMode => EvKeyCode::KEY_3D_MODE.code(),
            KeyCode::KeyNextFavorite => EvKeyCode::KEY_NEXT_FAVORITE.code(),
            KeyCode::KeyStopRecord => EvKeyCode::KEY_STOP_RECORD.code(),
            KeyCode::KeyPauseRecord => EvKeyCode::KEY_PAUSE_RECORD.code(),
            KeyCode::KeyVod => EvKeyCode::KEY_VOD.code(),
            KeyCode::KeyUnmute => EvKeyCode::KEY_UNMUTE.code(),
            KeyCode::KeyFastreverse => EvKeyCode::KEY_FASTREVERSE.code(),
            KeyCode::KeySlowreverse => EvKeyCode::KEY_SLOWREVERSE.code(),
            KeyCode::KeyData => EvKeyCode::KEY_DATA.code(),
            KeyCode::KeyOnscreenKeyboard => EvKeyCode::KEY_ONSCREEN_KEYBOARD.code(),
            KeyCode::KeyPrivacyScreenToggle => EvKeyCode::KEY_PRIVACY_SCREEN_TOGGLE.code(),
            KeyCode::KeySelectiveScreenshot => EvKeyCode::KEY_SELECTIVE_SCREENSHOT.code(),
            KeyCode::KeyNextElement => 635,
            KeyCode::KeyPreviousElement => 636,
            KeyCode::KeyAutopilotEngageToggle => 637,
            KeyCode::KeyMarkWaypoint => 638,
            KeyCode::KeySos => 639,
            KeyCode::KeyNavChart => 640,
            KeyCode::KeyFishingChart => 641,
            KeyCode::KeySingleRangeRadar => 642,
            KeyCode::KeyDualRangeRadar => 643,
            KeyCode::KeyRadarOverlay => 644,
            KeyCode::KeyTraditionalSonar => 645,
            KeyCode::KeyClearvuSonar => 646,
            KeyCode::KeySidevuSonar => 647,
            KeyCode::KeyNavInfo => 648,
            KeyCode::KeyBrightnessMenu => 649,
            KeyCode::KeyMacro1 => 656,
            KeyCode::KeyMacro2 => 657,
            KeyCode::KeyMacro3 => 658,
            KeyCode::KeyMacro4 => 659,
            KeyCode::KeyMacro5 => 660,
            KeyCode::KeyMacro6 => 661,
            KeyCode::KeyMacro7 => 662,
            KeyCode::KeyMacro8 => 663,
            KeyCode::KeyMacro9 => 664,
            KeyCode::KeyMacro10 => 665,
            KeyCode::KeyMacro11 => 666,
            KeyCode::KeyMacro12 => 667,
            KeyCode::KeyMacro13 => 668,
            KeyCode::KeyMacro14 => 669,
            KeyCode::KeyMacro15 => 670,
            KeyCode::KeyMacro16 => 671,
            KeyCode::KeyMacro17 => 672,
            KeyCode::KeyMacro18 => 673,
            KeyCode::KeyMacro19 => 674,
            KeyCode::KeyMacro20 => 675,
            KeyCode::KeyMacro21 => 676,
            KeyCode::KeyMacro22 => 677,
            KeyCode::KeyMacro23 => 678,
            KeyCode::KeyMacro24 => 679,
            KeyCode::KeyMacro25 => 680,
            KeyCode::KeyMacro26 => 681,
            KeyCode::KeyMacro27 => 682,
            KeyCode::KeyMacro28 => 683,
            KeyCode::KeyMacro29 => 684,
            KeyCode::KeyMacro30 => 685,
            KeyCode::KeyMacroRecordStart => 688,
            KeyCode::KeyMacroRecordStop => 689,
            KeyCode::KeyMacroPresetCycle => 690,
            KeyCode::KeyMacroPreset1 => 691,
            KeyCode::KeyMacroPreset2 => 692,
            KeyCode::KeyMacroPreset3 => 693,
            KeyCode::KeyKbdLcdMenu1 => 696,
            KeyCode::KeyKbdLcdMenu2 => 697,
            KeyCode::KeyKbdLcdMenu3 => 698,
            KeyCode::KeyKbdLcdMenu4 => 699,
            KeyCode::KeyKbdLcdMenu5 => 700,
            KeyCode::KeyPerformance => 701,
            KeyCode::BtnTriggerHappy => 704,
            KeyCode::BtnTriggerHappy1 => EvKeyCode::BTN_TRIGGER_HAPPY1.code(),
            KeyCode::BtnTriggerHappy2 => EvKeyCode::BTN_TRIGGER_HAPPY2.code(),
            KeyCode::BtnTriggerHappy3 => EvKeyCode::BTN_TRIGGER_HAPPY3.code(),
            KeyCode::BtnTriggerHappy4 => EvKeyCode::BTN_TRIGGER_HAPPY4.code(),
            KeyCode::BtnTriggerHappy5 => EvKeyCode::BTN_TRIGGER_HAPPY5.code(),
            KeyCode::BtnTriggerHappy6 => EvKeyCode::BTN_TRIGGER_HAPPY6.code(),
            KeyCode::BtnTriggerHappy7 => EvKeyCode::BTN_TRIGGER_HAPPY7.code(),
            KeyCode::BtnTriggerHappy8 => EvKeyCode::BTN_TRIGGER_HAPPY8.code(),
            KeyCode::BtnTriggerHappy9 => EvKeyCode::BTN_TRIGGER_HAPPY9.code(),
            KeyCode::BtnTriggerHappy10 => EvKeyCode::BTN_TRIGGER_HAPPY10.code(),
            KeyCode::BtnTriggerHappy11 => EvKeyCode::BTN_TRIGGER_HAPPY11.code(),
            KeyCode::BtnTriggerHappy12 => EvKeyCode::BTN_TRIGGER_HAPPY12.code(),
            KeyCode::BtnTriggerHappy13 => EvKeyCode::BTN_TRIGGER_HAPPY13.code(),
            KeyCode::BtnTriggerHappy14 => EvKeyCode::BTN_TRIGGER_HAPPY14.code(),
            KeyCode::BtnTriggerHappy15 => EvKeyCode::BTN_TRIGGER_HAPPY15.code(),
            KeyCode::BtnTriggerHappy16 => EvKeyCode::BTN_TRIGGER_HAPPY16.code(),
            KeyCode::BtnTriggerHappy17 => EvKeyCode::BTN_TRIGGER_HAPPY17.code(),
            KeyCode::BtnTriggerHappy18 => EvKeyCode::BTN_TRIGGER_HAPPY18.code(),
            KeyCode::BtnTriggerHappy19 => EvKeyCode::BTN_TRIGGER_HAPPY19.code(),
            KeyCode::BtnTriggerHappy20 => EvKeyCode::BTN_TRIGGER_HAPPY20.code(),
            KeyCode::BtnTriggerHappy21 => EvKeyCode::BTN_TRIGGER_HAPPY21.code(),
            KeyCode::BtnTriggerHappy22 => EvKeyCode::BTN_TRIGGER_HAPPY22.code(),
            KeyCode::BtnTriggerHappy23 => EvKeyCode::BTN_TRIGGER_HAPPY23.code(),
            KeyCode::BtnTriggerHappy24 => EvKeyCode::BTN_TRIGGER_HAPPY24.code(),
            KeyCode::BtnTriggerHappy25 => EvKeyCode::BTN_TRIGGER_HAPPY25.code(),
            KeyCode::BtnTriggerHappy26 => EvKeyCode::BTN_TRIGGER_HAPPY26.code(),
            KeyCode::BtnTriggerHappy27 => EvKeyCode::BTN_TRIGGER_HAPPY27.code(),
            KeyCode::BtnTriggerHappy28 => EvKeyCode::BTN_TRIGGER_HAPPY28.code(),
            KeyCode::BtnTriggerHappy29 => EvKeyCode::BTN_TRIGGER_HAPPY29.code(),
            KeyCode::BtnTriggerHappy30 => EvKeyCode::BTN_TRIGGER_HAPPY30.code(),
            KeyCode::BtnTriggerHappy31 => EvKeyCode::BTN_TRIGGER_HAPPY31.code(),
            KeyCode::BtnTriggerHappy32 => EvKeyCode::BTN_TRIGGER_HAPPY32.code(),
            KeyCode::BtnTriggerHappy33 => EvKeyCode::BTN_TRIGGER_HAPPY33.code(),
            KeyCode::BtnTriggerHappy34 => EvKeyCode::BTN_TRIGGER_HAPPY34.code(),
            KeyCode::BtnTriggerHappy35 => EvKeyCode::BTN_TRIGGER_HAPPY35.code(),
            KeyCode::BtnTriggerHappy36 => EvKeyCode::BTN_TRIGGER_HAPPY36.code(),
            KeyCode::BtnTriggerHappy37 => EvKeyCode::BTN_TRIGGER_HAPPY37.code(),
            KeyCode::BtnTriggerHappy38 => EvKeyCode::BTN_TRIGGER_HAPPY38.code(),
            KeyCode::BtnTriggerHappy39 => EvKeyCode::BTN_TRIGGER_HAPPY39.code(),
            KeyCode::BtnTriggerHappy40 => EvKeyCode::BTN_TRIGGER_HAPPY40.code(),
            KeyCode::KeyMax => 767,
        }
    }
}

/// The devices with keys, by file name
struct Devices {
    open: Vec<(OsString, evdev::Device)>,
    /// Reports added devices, unless that failed or `/dev/input` is gone
    watch: Option<File>,
}

impl Devices {
    /// Reads the devices, and closes those that were disconnected.
    fn read(&mut self) -> Vec<AttributeSet<evdev::KeyCode>> {
        let mut states = Vec::with_capacity(self.open.len());
        self.open.retain(|(_, device)| match device.get_key_state() {
            Ok(state) => {
                states.push(state);
                true
            }
            Err(error) => error.raw_os_error() != Some(libc::ENODEV),
        });
        states
    }

    /// Opens devices added since the last call, and returns whether there may
    /// be any.
    fn update(&mut self) -> bool {
        let Some(watch) = &self.watch else {
            self.watch = watch_devices().ok();
            return self.watch.is_some() && self.open_all().is_ok();
        };
        let events = read_events(watch);
        let changed = !events.is_empty();
        for (mask, name) in events {
            if mask & libc::IN_IGNORED != 0 {
                // The folder goes away with its last device
                self.watch = None;
            } else {
                let _ = self.open(name);
            }
        }
        changed
    }

    /// Opens every device, and returns whether any needs more permission.
    fn open_all(&mut self) -> io::Result<bool> {
        let mut permission_denied = false;
        for entry in fs::read_dir(DEVICES)?.flatten() {
            if let Err(error) = self.open(entry.file_name()) {
                permission_denied |= error.kind() == io::ErrorKind::PermissionDenied;
            }
        }
        Ok(permission_denied)
    }

    /// Opens a device if it has keys and isn't open yet.
    fn open(&mut self, name: OsString) -> io::Result<()> {
        if name.as_bytes().starts_with(b"event") && self.open.iter().all(|(open, _)| *open != name)
        {
            let device = evdev::Device::open(Path::new(DEVICES).join(&name))?;
            if device.supported_keys().is_some() {
                self.open.push((name, device));
            }
        }
        Ok(())
    }
}

/// Watches for devices being added, and for the permissions they get afterwards.
fn watch_devices() -> io::Result<File> {
    let path = c"/dev/input";
    // SAFETY: the path ends in a nul, and only the `File` owns the descriptor
    unsafe {
        let fd = libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let watch = File::from_raw_fd(fd);
        if libc::inotify_add_watch(fd, path.as_ptr(), libc::IN_CREATE | libc::IN_ATTRIB) < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(watch)
    }
}

/// Reads the mask and file name of each waiting event.
fn read_events(mut watch: &File) -> Vec<(u32, OsString)> {
    let mut events = Vec::new();
    let mut buffer = [0; 4096];
    while let Ok(length @ 1..) = watch.read(&mut buffer) {
        let mut rest = &buffer[..length];
        // Laid out as in `libc::inotify_event`, with the name after it
        while let Some((header, after)) = rest.split_first_chunk::<16>() {
            let field = |at: usize| u32::from_ne_bytes([0, 1, 2, 3].map(|i| header[at + i]));
            let (name, after) = after.split_at(field(12) as usize);
            let name = CStr::from_bytes_until_nul(name).unwrap_or_default();
            events.push((field(4), OsStr::from_bytes(name.to_bytes()).to_owned()));
            rest = after;
        }
    }
    events
}

/// Key states read from every device at once
pub struct SnapshotBackend {
    states: Vec<AttributeSet<evdev::KeyCode>>,
}

impl SnapshotBackend {
    /// Checks if a specific key was pressed on any device.
    pub fn is_pressed(&self, key: KeyCode) -> bool {
        let ev_key = evdev::KeyCode(InputHandlerBackend::to_evdev_code(key));
        self.states.iter().any(|state| state.contains(ev_key))
    }
}
