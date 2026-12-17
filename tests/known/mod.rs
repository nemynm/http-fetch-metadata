// SPDX-License-Identifier: MIT OR Apache-2.0

//! Expected mappings shared by integration tests and fuzzing.
//! Keep these independent of the classifiers. The fuzz generator selects
//! entries by index, so preserve the order when adding new spellings.

use http_fetch_metadata::{FetchDest, FetchMode, FetchSite};

pub const SITES: &[(&str, FetchSite)] = &[
    ("cross-site", FetchSite::CrossSite),
    ("none", FetchSite::None),
    ("same-origin", FetchSite::SameOrigin),
    ("same-site", FetchSite::SameSite),
];

pub const MODES: &[(&str, FetchMode)] = &[
    ("navigate", FetchMode::Navigate),
    ("same-origin", FetchMode::SameOrigin),
    ("websocket", FetchMode::WebSocket),
    ("cors", FetchMode::Cors),
    ("webtransport", FetchMode::WebTransport),
    ("no-cors", FetchMode::NoCors),
];

pub const DESTS: &[(&str, FetchDest)] = &[
    ("empty", FetchDest::Empty),
    ("audio", FetchDest::Audio),
    ("audioworklet", FetchDest::AudioWorklet),
    ("document", FetchDest::Document),
    ("embed", FetchDest::Embed),
    ("font", FetchDest::Font),
    ("frame", FetchDest::Frame),
    ("iframe", FetchDest::IFrame),
    ("image", FetchDest::Image),
    ("json", FetchDest::Json),
    ("manifest", FetchDest::Manifest),
    ("object", FetchDest::Object),
    ("paintworklet", FetchDest::PaintWorklet),
    ("report", FetchDest::Report),
    ("script", FetchDest::Script),
    ("serviceworker", FetchDest::ServiceWorker),
    ("sharedworker", FetchDest::SharedWorker),
    ("style", FetchDest::Style),
    ("text", FetchDest::Text),
    ("track", FetchDest::Track),
    ("video", FetchDest::Video),
    ("webidentity", FetchDest::WebIdentity),
    ("worker", FetchDest::Worker),
    ("xslt", FetchDest::Xslt),
];
