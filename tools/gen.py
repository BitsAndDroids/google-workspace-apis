#!/usr/bin/env python3
"""Generates Rust types and typestate request builders from Google discovery documents.

Usage: python3 gen.py <drive|keep|gmail> <discovery-dir> <output-dir>

Reads `<discovery-dir>/<api>.json` and writes `<api>_types.rs` (and `<api>_requests.rs` for
drive and keep) to `<output-dir>`. Use `tools/regenerate.sh` to download the latest discovery
documents and update the sources in `src/`.
"""
import json
import re
import sys

KEYWORDS = {
    "as", "break", "const", "continue", "else", "enum", "extern", "false", "fn", "for", "if",
    "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "static",
    "struct", "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn",
    "abstract", "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized",
    "virtual", "yield", "try",
}
NO_RAW = {"self", "super", "crate", "Self"}
GLOBAL_PARAMS = {
    "alt", "prettyPrint", "fields", "callback", "upload_protocol", "uploadType", "$.xgafv", "key",
    "oauth_token", "access_token", "quotaUser",
}


def snake(name):
    s = re.sub(r"[^A-Za-z0-9]+", "_", name)
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", s)
    s = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", s)
    return s.strip("_").lower()


def pascal(name):
    return "".join(p[:1].upper() + p[1:] for p in re.split(r"[^A-Za-z0-9]+", name) if p)


def ident(name):
    s = snake(name)
    if s in NO_RAW:
        return s + "_"
    if s in KEYWORDS:
        return "r#" + s
    return s


def doc(text, indent=""):
    if not text:
        return []
    text = text.replace("\r", "").replace("](/", "](https://developers.google.com/")
    return [f"{indent}///{(' ' + line) if line.strip() else ''}".rstrip() for line in text.split("\n")]


def is_deprecated(obj):
    return obj.get("deprecated") or obj.get("description", "").startswith("Deprecated")


class TypeGen:
    def __init__(self, schemas, include=None, external=None):
        self.schemas = schemas
        self.external = set(external or [])
        self.include = include
        self.structs = []  # (name, description, fields)
        self.emitted = set()
        self.edges = {}  # struct -> set of structs referenced without indirection

    def rust_type(self, owner, field, s, edges):
        if "$ref" in s:
            ref = s["$ref"]
            edges.add(ref)
            if ref not in self.external:
                self.ensure(ref)
            return ref, None
        t = s.get("type")
        fmt = s.get("format")
        if t == "string":
            if fmt in ("date-time", "google-datetime"):
                return "chrono::DateTime<chrono::Utc>", None
            if fmt in ("int64", "uint64"):
                return "i64", "int64"
            return "String", None
        if t == "integer":
            return ("u32" if fmt == "uint32" else "i32"), None
        if t == "number":
            return ("f32" if fmt == "float" else "f64"), None
        if t == "boolean":
            return "bool", None
        if t == "any":
            return "serde_json::Value", None
        if t == "array":
            inner, _ = self.rust_type(owner, field, s["items"], set())
            return f"Vec<{inner}>", None
        if t == "object":
            if "properties" in s:
                name = owner + pascal(field)
                edges.add(name)
                self.add_struct(name, s)
                return name, None
            if isinstance(s.get("additionalProperties"), dict):
                inner, _ = self.rust_type(owner, field + "Value", s["additionalProperties"], set())
                return f"std::collections::HashMap<String, {inner}>", None
            return "serde_json::Value", None
        return "serde_json::Value", None

    def ensure(self, name):
        if name in self.emitted or name in self.external:
            return
        self.add_struct(name, self.schemas[name])

    def add_struct(self, name, schema):
        if name in self.emitted:
            return
        self.emitted.add(name)
        entry = [name, schema.get("description", ""), []]
        self.structs.append(entry)
        edges = set()
        for prop, ps in sorted(schema.get("properties", {}).items()):
            ty, special = self.rust_type(name, prop, ps, edges)
            entry[2].append((prop, ty, special, ps))
        self.edges[name] = edges

    def generate_all(self):
        names = self.include if self.include is not None else sorted(self.schemas)
        for n in names:
            self.ensure(n)

    def reaches(self, start, target, seen=None):
        seen = seen or set()
        for nxt in self.edges.get(start, ()):
            if nxt == target:
                return True
            if nxt not in seen:
                seen.add(nxt)
                if self.reaches(nxt, target, seen):
                    return True
        return False

    def render(self):
        out = []
        for name, desc, fields in self.structs:
            out.extend(doc(desc))
            out.append("#[derive(Serialize, Deserialize, PartialEq, Debug, Clone, Default, JsonSchema)]")
            out.append(f"pub struct {name} {{")
            for prop, ty, special, ps in fields:
                if ty in self.edges and (ty == name or self.reaches(ty, name)):
                    ty = f"Box<{ty}>"
                out.extend(doc(ps.get("description", ""), "    "))
                if ps.get("enum") and ps.get("enumDescriptions"):
                    out.append("    ///")
                    out.append("    /// Possible values:")
                    for v, d in zip(ps["enum"], ps["enumDescriptions"]):
                        out.append(f"    /// * `{v}` - {d}".rstrip())
                attrs = []
                fid = ident(prop)
                if fid.removeprefix("r#") != prop:
                    attrs.append(f'rename = "{prop}"')
                attrs += ["default", 'skip_serializing_if = "Option::is_none"']
                if special == "int64":
                    attrs += [
                        'deserialize_with = "crate::utils::deserialize::deserialize_int64_string::deserialize"',
                        'serialize_with = "crate::utils::serialize::serialize_int64_string::serialize"',
                    ]
                if is_deprecated(ps):
                    out.append(f"    #[deprecated]")
                out.append(f"    #[serde({', '.join(attrs)})]")
                out.append(f"    pub {fid}: Option<{ty}>,")
            out.append("}")
            out.append("")
        return "\n".join(out)


class RequestGen:
    def __init__(self, d, cfg):
        self.d = d
        self.cfg = cfg
        self.base = d["rootUrl"] + d["servicePath"]
        self.client = cfg["client"]
        self.modes = []
        self.entries = []
        self.impls = []

    def methods(self, res=None, prefix=()):
        res = res if res is not None else self.d["resources"]
        for rname, rv in sorted(res.items()):
            for mname, mv in sorted(rv.get("methods", {}).items()):
                yield prefix + (rname,), mname, mv
            yield from self.methods(rv.get("resources", {}), prefix + (rname,))

    def fn_name(self, path, mname):
        key = ".".join(path + (mname,))
        if key in self.cfg["names"]:
            return self.cfg["names"][key]
        res = path[-1]
        noun = self.cfg["plural"].get(res, snake(res)) if mname == "list" else self.cfg["singular"][res]
        return f"{snake(mname)}_{noun}"

    def gen(self):
        for path, mname, mv in self.methods():
            self.gen_method(path, mname, mv)

    def gen_method(self, path, mname, mv):
        fn = self.fn_name(path, mname)
        mode = "".join(pascal(p) for p in path) + pascal(mname) + "Mode"
        params = mv.get("parameters", {})
        order = mv.get("parameterOrder", [])
        req = mv.get("request", {}).get("$ref")
        resp = mv.get("response", {}).get("$ref")
        deprecated = is_deprecated(mv)
        download = mv.get("supportsMediaDownload")
        upload = mv.get("supportsMediaUpload")

        self.modes.append(f"/// Request mode for `{mv['id']}`.\npub struct {mode};")

        args = []
        arg_docs = []
        body_lines = []
        for p in order:
            ps = params[p]
            args.append(f"{ident(p)}: &str")
            arg_docs.append(f"/// * `{ident(p)}` - {ps.get('description', '').splitlines()[0] if ps.get('description') else ''}".rstrip())
            if ps["location"] == "query":
                body_lines.append(f'        builder.request.set_param("{p}", {ident(p)});')
        body_ty = "()"
        body_val = "None"
        if req:
            body_ty = req
            arg_name = snake(req)
            if arg_name in [a.split(":")[0] for a in args]:
                arg_name = "body"
            arg_name = ident(arg_name)
            args.append(f"{arg_name}: {req}")
            arg_docs.append(f"/// * `{arg_name}` - The request body.")
            body_val = f"Some({arg_name})"

        url = re.sub(r"\{\+?([A-Za-z0-9_]+)\}", lambda m: "{" + ident(m.group(1)) + "}", mv["path"])
        url_expr = f'format!("{{BASE_URL}}{url}")' if "{" in url else f'format!("{{BASE_URL}}{url}")'

        lines = []
        lines += doc(mv.get("description", ""), "    ")
        lines.append("    ///")
        lines.append(f"    /// `{mv['httpMethod']} {mv['path']}`")
        if arg_docs:
            lines.append("    ///")
            lines.append("    /// # Arguments")
            lines.append("    ///")
            lines += ["    " + a for a in arg_docs]
        example_args = []
        for a in args:
            n, t = a.split(": ")
            example_args.append(f'"{n.removeprefix("r#")}"' if t == "&str" else f"{t}::default()")
        lines += [
            "    ///",
            "    /// # Examples",
            "    ///",
            "    /// ```rust",
            f"    /// let res = {self.client}::new(client)",
            f"    ///     .{fn}({', '.join(example_args)})",
            "    ///     .request()",
            "    ///     .await?;",
            "    /// ```",
        ]
        if deprecated:
            lines.append(f'    #[deprecated(note = "{mv.get("description", "Deprecated").splitlines()[0]}")]')
        lines.append(f"    pub fn {fn}(self, {', '.join(args)}) -> {self.client}<'a, {mode}, {body_ty}> {{".replace("(self, )", "(self)"))
        call = f"self.into_mode(Method::{mv['httpMethod']}, {url_expr}, {body_val})"
        if body_lines:
            lines.append(f"        let mut builder = {call};")
            lines += body_lines
            lines.append("        builder")
        else:
            lines.append(f"        {call}")
        lines.append("    }")
        self.entries.append("\n".join(lines))

        # mode impl
        im = [f"impl<'a> {self.client}<'a, {mode}, {body_ty}> {{"]
        for p, ps in sorted(params.items()):
            if p in GLOBAL_PARAMS or p in order:
                continue
            setter = self.cfg.get("setter_names", {}).get(p, ident(p))
            t = ps["type"]
            rt = {"boolean": "bool", "integer": "u32" if ps.get("format") == "uint32" else "i32"}.get(t, "&str")
            im += doc(ps.get("description", ""), "    ")
            if ps.get("enum") and ps.get("enumDescriptions"):
                im.append("    ///")
                im.append("    /// Possible values:")
                for v, dd in zip(ps["enum"], ps["enumDescriptions"]):
                    im.append(f"    /// * `{v}` - {dd}".rstrip())
            if ps.get("repeated"):
                im.append("    ///")
                im.append("    /// Can be called multiple times to add multiple values.")
            if is_deprecated(ps):
                im.append("    #[deprecated]")
            im.append(f"    pub fn {setter}(mut self, value: {rt}) -> Self {{")
            if ps.get("repeated"):
                im.append(f'        self.request.add_repeated_param("{p}", value);')
            else:
                im.append(f'        self.request.set_param("{p}", value);')
            im.append("        self")
            im.append("    }")
            im.append("")
        if download and not resp:
            im += [
                "    /// Executes the request and returns the raw content.",
                "    pub async fn request(&mut self) -> Result<SuccessResult<Vec<u8>>, ApiError> {",
                "        self.execute_bytes().await",
                "    }",
            ]
        else:
            rt = resp or "()"
            im += [
                "    /// Executes the request.",
                f"    pub async fn request(&mut self) -> Result<SuccessResult<{rt}>, ApiError> {{",
                "        self.execute().await",
                "    }",
            ]
            if download:
                im += [
                    "",
                    "    /// Executes the request with `alt=media` and returns the raw content",
                    "    /// instead of the metadata.",
                    "    pub async fn download(&mut self) -> Result<SuccessResult<Vec<u8>>, ApiError> {",
                    '        self.request.set_param("alt", "media");',
                    "        self.execute_bytes().await",
                    "    }",
                ]
        if upload:
            simple = mv["mediaUpload"]["protocols"]["simple"]["path"]
            upload_base = self.d["rootUrl"] + simple.lstrip("/")
            upload_base = upload_base[: upload_base.index(self.d["servicePath"]) + len(self.d["servicePath"])]
            im += [
                "",
                "    /// Executes the request as a multipart upload: the request body is sent as metadata",
                "    /// together with the provided content.",
                "    ///",
                f"    /// Maximum file size: {mv['mediaUpload'].get('maxSize', 'unspecified')} bytes. Accepted MIME types: {', '.join(mv['mediaUpload'].get('accept', []))}.",
                "    ///",
                "    /// # Arguments",
                "    ///",
                "    /// * `content` - The file content",
                "    /// * `mime_type` - The MIME type of the content",
                f"    pub async fn upload(&mut self, content: &[u8], mime_type: &str) -> Result<SuccessResult<{resp}>, ApiError> {{",
                f'        self.request.url = self.request.url.replacen(BASE_URL, "{upload_base}", 1);',
                '        self.request.set_param("uploadType", "multipart");',
                "        match &self.body {",
                "            Some(body) => self.request.set_multipart_body(body, content, mime_type)?,",
                "            None => self.request.set_multipart_body(&serde_json::json!({}), content, mime_type)?,",
                "        }",
                "        self.request.execute().await",
                "    }",
            ]
        im.append("}")
        self.impls.append("\n".join(im))

    def render(self):
        c = self.client
        out = [
            "// Generated from the discovery document; see the module documentation.",
            "#![allow(clippy::too_many_arguments)]",
            "#![allow(rustdoc::bare_urls, rustdoc::invalid_html_tags, rustdoc::broken_intra_doc_links)]",
            "use reqwest::Method;",
            "use serde::{de::DeserializeOwned, Serialize};",
            "",
            "use crate::{",
            "    auth::client::GoogleClient,",
            "    utils::request::{ApiError, Request, SuccessResult},",
            "};",
            "",
            "#[allow(unused_imports)]",
            "use super::types::*;",
            "",
            f'pub(crate) const BASE_URL: &str = "{self.base}";',
            "",
            "/// Indicates that the client is not yet initialized with a specific request.",
            "pub struct Uninitialized;",
            "",
        ]
        out += self.modes
        out += [
            "",
            f"/// Client for the {self.d['title']}.",
            "///",
            "/// The generic type parameter `T` determines the request mode, which affects which",
            "/// methods are available. `B` is the type of the request body.",
            f"pub struct {c}<'a, T = Uninitialized, B = ()> {{",
            "    pub(super) request: Request<'a>,",
            "    pub(super) body: Option<B>,",
            "    _mode: std::marker::PhantomData<T>,",
            "}",
            "",
            f"impl<'a> {c}<'a, Uninitialized, ()> {{",
            "    /// Creates a new client using the provided Google client for authentication.",
            "    pub fn new(client: &'a mut GoogleClient) -> Self {",
            "        Self {",
            "            request: Request::new(client),",
            "            body: None,",
            "            _mode: std::marker::PhantomData,",
            "        }",
            "    }",
            "",
            f"    fn into_mode<M, B>(self, method: Method, url: String, body: Option<B>) -> {c}<'a, M, B> {{",
            f"        let mut builder = {c} {{",
            "            request: self.request,",
            "            body,",
            "            _mode: std::marker::PhantomData,",
            "        };",
            "        builder.request.url = url;",
            "        builder.request.method = method;",
            "        builder",
            "    }",
            "",
        ]
        out.append("\n\n".join(self.entries))
        out += [
            "}",
            "",
            f"impl<'a, T, B: Serialize> {c}<'a, T, B> {{",
            "    /// Selector specifying which fields to include in a partial response,",
            '    /// for example `"id,name"` or `"*"` for all fields.',
            "    pub fn fields(mut self, fields: &str) -> Self {",
            '        self.request.set_param("fields", fields);',
            "        self",
            "    }",
            "",
            "    /// Returns a mutable reference to the request body, if the request has one.",
            "    pub fn body_mut(&mut self) -> Option<&mut B> {",
            "        self.body.as_mut()",
            "    }",
            "",
            "    pub(super) async fn execute<R: DeserializeOwned>(&mut self) -> Result<SuccessResult<R>, ApiError> {",
            "        if let Some(body) = &self.body {",
            "            self.request.set_json_body(body)?;",
            "        }",
            "        self.request.execute().await",
            "    }",
            "",
            "    #[allow(dead_code)]",
            "    pub(super) async fn execute_bytes(&mut self) -> Result<SuccessResult<Vec<u8>>, ApiError> {",
            "        if let Some(body) = &self.body {",
            "            self.request.set_json_body(body)?;",
            "        }",
            "        self.request.execute_bytes().await",
            "    }",
            "}",
            "",
        ]
        out.append("\n\n".join(self.impls))
        out.append("")
        return "\n".join(out)


TYPES_HEADER = """// Generated from the discovery document; see the module documentation.
#![allow(deprecated)]
#![allow(rustdoc::bare_urls, rustdoc::invalid_html_tags, rustdoc::broken_intra_doc_links)]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

"""


def main():
    which = sys.argv[1]
    base = sys.argv[2]
    out_dir = sys.argv[3]
    d = json.load(open(f"{base}/{which}.json"))
    if which == "gmail":
        include = [
            "Profile", "Label", "ListLabelsResponse", "Thread", "ListThreadsResponse",
            "History", "ListHistoryResponse", "BatchModifyMessagesRequest",
            "BatchDeleteMessagesRequest", "ModifyThreadRequest",
        ]
        tg = TypeGen(d["schemas"], include, external=["Message"])
        tg.generate_all()
        open(f"{out_dir}/gmail_types.rs", "w").write(tg.render())
        return
    cfg = CONFIGS[which]
    tg = TypeGen(d["schemas"])
    tg.generate_all()
    open(f"{out_dir}/{which}_types.rs", "w").write(TYPES_HEADER + tg.render())
    rg = RequestGen(d, cfg)
    rg.gen()
    open(f"{out_dir}/{which}_requests.rs", "w").write(rg.render())


CONFIGS = {
    "drive": {
        "client": "DriveClient",
        "singular": {
            "files": "file", "permissions": "permission", "comments": "comment", "replies": "reply",
            "revisions": "revision", "drives": "drive", "teamdrives": "team_drive", "changes": "change",
            "apps": "app", "accessproposals": "access_proposal", "approvals": "approval",
            "operations": "operation", "about": "about", "channels": "channel",
        },
        "plural": {"teamdrives": "team_drives", "accessproposals": "access_proposals"},
        "names": {
            "changes.getStartPageToken": "get_changes_start_page_token",
            "changes.watch": "watch_changes",
            "files.emptyTrash": "empty_trash",
            "files.generateIds": "generate_file_ids",
            "files.generateCseToken": "generate_cse_token",
            "files.listLabels": "list_file_labels",
            "files.modifyLabels": "modify_file_labels",
        },
        "setter_names": {"q": "query"},
    },
    "keep": {
        "client": "KeepClient",
        "singular": {"notes": "note", "permissions": "permissions", "media": "media"},
        "plural": {},
        "names": {
            "media.download": "get_attachment",
            "notes.permissions.batchCreate": "batch_create_permissions",
            "notes.permissions.batchDelete": "batch_delete_permissions",
        },
        "setter_names": {},
    },
}

if __name__ == "__main__":
    main()
