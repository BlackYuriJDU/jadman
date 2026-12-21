//! Loads `plugins/debrid/alldebrid.lua` in a plain Lua state with a mocked
//! `jadm` table: canned AllDebrid answers, a dummy key, no network (#7).

use mlua::{Function, Lua, Table, Value};

const PLUGIN: &str = include_str!("../../../plugins/debrid/alldebrid.lua");
const KEY: &str = "dummy-test-key-0000";

/// A Lua state with the plugin loaded. `answers` maps an API path to the JSON
/// returned for it; every request is logged in `calls` and every print in `out`.
fn plugin(answers: &[(&str, &str)], key: Option<&str>) -> Lua {
    plugin_source(PLUGIN, answers, key)
}

fn plugin_source(source: &str, answers: &[(&str, &str)], key: Option<&str>) -> Lua {
    let lua = Lua::new();
    let g = lua.globals();
    let answers_t = lua.create_table().unwrap();
    for (path, body) in answers {
        answers_t.set(*path, *body).unwrap();
    }
    g.set("ANSWERS", answers_t).unwrap();
    g.set("TEST_KEY", key).unwrap();
    lua.load(
        r##"
        calls, out, resolvers = {}, {}, {}
        print = function(...)
            local parts = {}
            for i = 1, select("#", ...) do parts[#parts + 1] = tostring(select(i, ...)) end
            out[#out + 1] = table.concat(parts, " ")
        end
        os.getenv = function(name)
            if name == "ALLDEBRID_API_KEY" then return TEST_KEY end
            return nil
        end
        local function answer(url, body, headers)
            calls[#calls + 1] = { url = url, body = body, auth = headers and headers["Authorization"] }
            local path = url:gsub("^https://api%.alldebrid%.com", "")
            local text = ANSWERS[path]
            if not text then return 404, '{"status":"error","error":{"code":"NOT_MOCKED"}}' end
            return 200, text
        end
        jadm = {
            http = { post = answer, get = function(url, headers) return answer(url, "", headers) end },
            sleep = function(_) end,
            register_debrid = function(r) resolvers[#resolvers + 1] = r end,
        }
        "##,
    )
    .exec()
    .unwrap();
    lua.load(source).set_name("alldebrid.lua").exec().unwrap();
    drop(g);
    lua
}

fn resolver(lua: &Lua) -> Table<'_> {
    let rs: Table = lua.globals().get("resolvers").unwrap();
    assert_eq!(rs.raw_len(), 1);
    rs.get(1).unwrap()
}

fn resolve(lua: &Lua, url: &str) -> Option<String> {
    let f: Function = resolver(lua).get("resolve").unwrap();
    f.call(url).unwrap()
}

fn can_handle(lua: &Lua, url: &str) -> bool {
    let f: Function = resolver(lua).get("can_handle").unwrap();
    !matches!(
        f.call::<_, Value>(url).unwrap(),
        Value::Nil | Value::Boolean(false)
    )
}

fn output(lua: &Lua) -> String {
    let out: Table = lua.globals().get("out").unwrap();
    out.sequence_values::<String>()
        .map(|s| s.unwrap())
        .collect::<Vec<_>>()
        .join("\n")
}

fn calls(lua: &Lua) -> Vec<(String, String, Option<String>)> {
    let calls: Table = lua.globals().get("calls").unwrap();
    calls
        .sequence_values::<Table>()
        .map(|c| {
            let c = c.unwrap();
            (
                c.get("url").unwrap(),
                c.get("body").unwrap(),
                c.get("auth").unwrap(),
            )
        })
        .collect()
}

const MAGNET: &str = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=example";

#[test]
fn magnet_is_uploaded_polled_and_unlocked() {
    let lua = plugin(
        &[
            (
                "/v4/magnet/upload",
                r#"{"status":"success","data":{"magnets":[{"magnet":"m","id":4242,"ready":false}]}}"#,
            ),
            (
                "/v4.1/magnet/status",
                r#"{"status":"success","data":{"magnets":{"id":4242,"status":"Ready","statusCode":4}}}"#,
            ),
            (
                "/v4/magnet/files",
                r#"{"status":"success","data":{"magnets":[{"id":"4242","files":[{"n":"example.mkv","s":1,"l":"https:\/\/alldebrid.com\/f\/abc"}]}]}}"#,
            ),
            (
                "/v4/link/unlock",
                r#"{"status":"success","data":{"link":"https:\/\/dl.example.net\/abc\/example.mkv","filename":"example.mkv"}}"#,
            ),
        ],
        Some(KEY),
    );
    assert!(can_handle(&lua, MAGNET));
    assert_eq!(
        resolve(&lua, MAGNET).as_deref(),
        Some("https://dl.example.net/abc/example.mkv")
    );

    let calls = calls(&lua);
    let paths: Vec<&str> = calls.iter().map(|c| c.0.as_str()).collect();
    assert_eq!(
        paths,
        [
            "https://api.alldebrid.com/v4/magnet/upload",
            "https://api.alldebrid.com/v4.1/magnet/status",
            "https://api.alldebrid.com/v4/magnet/files",
            "https://api.alldebrid.com/v4/link/unlock",
        ]
    );
    assert!(
        calls[0]
            .1
            .starts_with("magnets[]=magnet%3A%3Fxt%3Durn%3Abtih%3A")
    );
    assert_eq!(calls[1].1, "id=4242");
    assert_eq!(calls[2].1, "id[]=4242");
    assert_eq!(calls[3].1, "link=https%3A%2F%2Falldebrid.com%2Ff%2Fabc");
    for (url, body, auth) in &calls {
        assert_eq!(auth.as_deref(), Some(format!("Bearer {KEY}").as_str()));
        assert!(
            !url.contains(KEY) && !body.contains(KEY),
            "key leaked into {url} {body}"
        );
    }
    assert!(!output(&lua).contains(KEY));
}

#[test]
fn missing_key_is_a_clear_error_and_sends_nothing() {
    let lua = plugin(&[], None);
    assert_eq!(resolve(&lua, MAGNET), None);
    assert!(calls(&lua).is_empty());
    assert!(
        output(&lua).contains("API key is not configured"),
        "{}",
        output(&lua)
    );
}

#[test]
fn rejected_key_names_the_error_code_but_not_the_key() {
    let lua = plugin(
        &[(
            "/v4/magnet/upload",
            r#"{"status":"error","error":{"code":"AUTH_BAD_APIKEY","message":"The auth apikey is invalid"}}"#,
        )],
        Some(KEY),
    );
    assert_eq!(resolve(&lua, MAGNET), None);
    let out = output(&lua);
    assert!(out.contains("AUTH_BAD_APIKEY"), "{out}");
    assert!(!out.contains(KEY), "{out}");
    assert_eq!(calls(&lua).len(), 1);
}

#[test]
fn failed_magnet_stops_polling() {
    let lua = plugin(
        &[
            (
                "/v4/magnet/upload",
                r#"{"status":"success","data":{"magnets":[{"id":7,"ready":false}]}}"#,
            ),
            (
                "/v4.1/magnet/status",
                r#"{"status":"success","data":{"magnets":{"id":7,"status":"Error","statusCode":8}}}"#,
            ),
        ],
        Some(KEY),
    );
    assert_eq!(resolve(&lua, MAGNET), None);
    assert_eq!(calls(&lua).len(), 2);
    assert!(output(&lua).contains("statusCode 8"));
}

#[test]
fn only_magnets_are_taken_by_default() {
    let lua = plugin(&[], Some(KEY));
    assert!(!can_handle(&lua, "https://1fichier.com/?abc"));
    assert!(!can_handle(&lua, "https://example.org/file.zip"));
}

#[test]
fn listed_hosts_are_unlocked_directly() {
    let source = PLUGIN.replace("local HOSTS = {}", r#"local HOSTS = { "1fichier.com" }"#);
    assert_ne!(source, PLUGIN, "HOSTS line not found");
    let lua = plugin_source(
        &source,
        &[(
            "/v4/link/unlock",
            r#"{"status":"success","data":{"link":"https:\/\/dl.example.net\/x.zip"}}"#,
        )],
        Some(KEY),
    );
    assert!(can_handle(&lua, "https://1fichier.com/?abc"));
    assert!(can_handle(&lua, "https://cdn.1fichier.com/?abc"));
    assert!(!can_handle(&lua, "https://not1fichier.com/?abc"));
    assert_eq!(
        resolve(&lua, "https://1fichier.com/?abc").as_deref(),
        Some("https://dl.example.net/x.zip")
    );
    assert_eq!(calls(&lua).len(), 1);
}
