use std::sync::{Arc, LazyLock};

use collections::HashMap;
use gpui::{Hsla, SharedString};

use crate::Appearance;

/// A family of icon themes.
pub struct IconThemeFamily {
    /// The unique ID for the icon theme family.
    pub id: String,
    /// The name of the icon theme family.
    pub name: SharedString,
    /// The author of the icon theme family.
    pub author: SharedString,
    /// The list of icon themes in the family.
    pub themes: Vec<IconTheme>,
}

/// An icon theme.
#[derive(Debug, PartialEq)]
pub struct IconTheme {
    /// The unique ID for the icon theme.
    pub id: String,
    /// The name of the icon theme.
    pub name: SharedString,
    /// The appearance of the icon theme (e.g., light or dark).
    pub appearance: Appearance,
    /// The icons used for directories.
    pub directory_icons: DirectoryIcons,
    /// The icons used for named directories.
    pub named_directory_icons: HashMap<String, DirectoryIcons>,
    /// The icons used for chevrons.
    pub chevron_icons: ChevronIcons,
    /// The mapping of file stems to their associated icon keys.
    pub file_stems: HashMap<String, String>,
    /// The mapping of file suffixes to their associated icon keys.
    pub file_suffixes: HashMap<String, String>,
    /// The mapping of icon keys to icon definitions.
    pub file_icons: HashMap<String, IconDefinition>,
}

/// The icons used for directories.
#[derive(Debug, PartialEq, Clone)]
pub struct DirectoryIcons {
    /// The path to the icon to use for a collapsed directory.
    pub collapsed: Option<SharedString>,
    /// The path to the icon to use for an expanded directory.
    pub expanded: Option<SharedString>,
}

/// The icons used for chevrons.
#[derive(Debug, PartialEq)]
pub struct ChevronIcons {
    /// The path to the icon to use for a collapsed chevron.
    pub collapsed: Option<SharedString>,
    /// The path to the icon to use for an expanded chevron.
    pub expanded: Option<SharedString>,
}

/// An icon definition.
#[derive(Debug, PartialEq)]
pub struct IconDefinition {
    /// The path to the icon file.
    pub path: SharedString,
}

const FILE_STEMS_BY_ICON_KEY: &[(&str, &[&str])] = &[
    (
        "changelog",
        &[
            "CHANGELOG",
            "CHANGELOG.md",
            "CHANGELOG.txt",
            "CHANGES",
            "CHANGES.md",
            "CHANGES.txt",
            "VERSION",
            "VERSION.md",
            "VERSION.txt",
            "changelog",
            "changelog.md",
            "changelog.txt",
        ],
    ),
    ("docker", &["Containerfile", "Dockerfile"]),
    ("heroku", &["Procfile"]),
    (
        "license",
        &[
            "COPYING",
            "COPYING.md",
            "COPYING.txt",
            "LICENCE",
            "LICENCE.md",
            "LICENCE.txt",
            "LICENSE",
            "LICENSE.md",
            "LICENSE.txt",
            "License",
            "License.md",
            "License.txt",
            "license",
            "license.md",
            "license.txt",
        ],
    ),
    ("makefile", &["GNUmakefile", "Makefile", "makefile"]),
    (
        "readme",
        &[
            "README",
            "README.md",
            "README.txt",
            "Readme.md",
            "readme",
            "readme.md",
            "readme.txt",
        ],
    ),
    ("ruby", &["Podfile"]),
    ("todo", &["TODO", "TODO.md", "TODO.txt", "todo", "todo.md", "todo.txt"]),
    ("tsconfig", &["tsconfig.json"]),
    ("yarn", &["yarn.lock"]),
];

const FILE_SUFFIXES_BY_ICON_KEY: &[(&str, &[&str])] = &[
    ("astro", &["astro"]),
    (
        "audio",
        &[
            "aac", "flac", "m4a", "mka", "mp3", "ogg", "opus", "wav", "wma", "wv",
        ],
    ),
    ("backup", &["bak"]),
    ("ballerina", &["bal"]),
    ("bicep", &["bicep"]),
    ("bun", &["lockb"]),
    ("c", &["c"]),
    ("c_header", &["h"]),
    ("cairo", &["cairo"]),
    ("code", &["handlebars", "metadata", "rkt", "scm"]),
    ("coffeescript", &["coffee"]),
    ("cpp", &["c++", "cc", "cpp", "cppm", "cxx", "inl", "ixx"]),
    ("cpp_header", &["h++", "hh", "hpp", "hxx"]),
    ("crystal", &["cr", "ecr"]),
    ("csharp", &["cs"]),
    ("csproj", &["csproj"]),
    ("css", &["css", "pcss", "postcss"]),
    ("csv", &["csv", "tsv"]),
    ("cue", &["cue"]),
    ("dart", &["dart"]),
    ("diff", &["diff"]),
    (
        "docker_compose",
        &[
            "docker-compose.yml",
            "docker-compose.yaml",
            "compose.yml",
            "compose.yaml",
        ],
    ),
    ("docker_ignore", &["dockerignore"]),
    ("document", &["mdx", "odp", "ods", "odt", "ppt", "pptx", "rtf", "txt"]),
    ("editorconfig", &["editorconfig"]),
    ("elixir", &["eex", "ex", "exs", "heex", "leex", "neex"]),
    ("elm", &["elm"]),
    (
        "erlang",
        &[
            "Emakefile",
            "app.src",
            "erl",
            "escript",
            "hrl",
            "rebar.config",
            "xrl",
            "yrl",
        ],
    ),
    (
        "eslint",
        &[
            "eslint.config.cjs",
            "eslint.config.cts",
            "eslint.config.js",
            "eslint.config.mjs",
            "eslint.config.mts",
            "eslint.config.ts",
            "eslintrc",
            "eslintrc.js",
            "eslintrc.json",
        ],
    ),
    ("font", &["otf", "ttf", "woff", "woff2"]),
    ("fsharp", &["fs"]),
    ("fsproj", &["fsproj"]),
    ("gitlab", &["gitlab-ci.yml", "gitlab-ci.yaml"]),
    ("gleam", &["gleam"]),
    ("go", &["go", "mod", "work"]),
    ("graphql", &["gql", "graphql", "graphqls"]),
    ("haskell", &["hs"]),
    ("hcl", &["hcl"]),
    (
        "helm",
        &[
            "helmfile.yaml",
            "helmfile.yml",
            "Chart.yaml",
            "Chart.yml",
            "Chart.lock",
            "values.yaml",
            "values.yml",
            "requirements.yaml",
            "requirements.yml",
            "tpl",
        ],
    ),
    ("html", &["htm", "html"]),
    (
        "image",
        &[
            "avif", "bmp", "gif", "heic", "heif", "ico", "j2k", "jfif", "jp2", "jpeg", "jpg",
            "jxl", "png", "psd", "qoi", "tiff", "webp",
        ],
    ),
    ("ipynb", &["ipynb"]),
    ("java", &["java"]),
    ("javascript", &["cjs", "js", "mjs"]),
    ("json", &["json", "jsonc"]),
    ("julia", &["jl"]),
    ("kdl", &["kdl"]),
    ("kotlin", &["kt"]),
    ("lock", &["lock"]),
    ("log", &["log"]),
    ("lua", &["lua"]),
    ("luau", &["luau"]),
    ("makefile", &["mk"]),
    ("markdown", &["markdown", "md"]),
    ("metal", &["metal"]),
    ("nim", &["nim", "nims", "nimble"]),
    ("nix", &["nix"]),
    ("ocaml", &["ml", "mli", "mlx"]),
    ("odin", &["odin"]),
    ("pdf", &["pdf"]),
    ("php", &["php"]),
    (
        "prettier",
        &[
            "prettier.config.cjs",
            "prettier.config.js",
            "prettier.config.mjs",
            "prettierignore",
            "prettierrc",
            "prettierrc.cjs",
            "prettierrc.js",
            "prettierrc.json",
            "prettierrc.json5",
            "prettierrc.mjs",
            "prettierrc.toml",
            "prettierrc.yaml",
            "prettierrc.yml",
        ],
    ),
    ("prisma", &["prisma"]),
    ("puppet", &["pp"]),
    ("python", &["py"]),
    ("r", &["r", "R"]),
    ("react", &["cjsx", "ctsx", "jsx", "mjsx", "mtsx", "tsx"]),
    ("roc", &["roc"]),
    ("ruby", &["rb"]),
    ("rust", &["rs"]),
    ("sass", &["sass", "scss"]),
    ("scala", &["scala", "sc"]),
    ("settings", &["conf", "ini"]),
    ("solidity", &["sol"]),
    (
        "storage",
        &[
            "accdb", "dat", "db", "dbf", "dll", "fmp", "fp7", "frm", "gdb", "ib", "ldf", "mdb",
            "mdf", "myd", "myi", "pdb", "RData", "rdata", "sav", "sdf", "sql", "sqlite",
        ],
    ),
    ("spreadsheet", &["xls", "xlsx"]),
    (
        "stylelint",
        &[
            "stylelint.config.cjs",
            "stylelint.config.js",
            "stylelint.config.mjs",
            "stylelintignore",
            "stylelintrc",
            "stylelintrc.cjs",
            "stylelintrc.js",
            "stylelintrc.json",
            "stylelintrc.mjs",
            "stylelintrc.yaml",
            "stylelintrc.yml",
        ],
    ),
    ("surrealql", &["surql"]),
    ("svelte", &["svelte"]),
    ("svg", &["svg"]),
    ("swift", &["swift"]),
    ("tcl", &["tcl"]),
    ("template", &["hbs", "plist", "xml"]),
    (
        "terminal",
        &[
            "bash",
            "bash_aliases",
            "bash_login",
            "bash_logout",
            "bash_profile",
            "bashrc",
            "fish",
            "nu",
            "profile",
            "ps1",
            "sh",
            "zlogin",
            "zlogout",
            "zprofile",
            "zsh",
            "zsh_aliases",
            "zsh_histfile",
            "zsh_history",
            "zshenv",
            "zshrc",
        ],
    ),
    ("terraform", &["tf", "tfvars"]),
    ("toml", &["toml"]),
    ("typescript", &["cts", "mts", "ts"]),
    ("v", &["v", "vsh", "vv"]),
    (
        "vcs",
        &[
            "COMMIT_EDITMSG",
            "EDIT_DESCRIPTION",
            "MERGE_MSG",
            "NOTES_EDITMSG",
            "TAG_EDITMSG",
            "gitattributes",
            "gitignore",
            "gitkeep",
            "gitmodules",
        ],
    ),
    ("vbproj", &["vbproj"]),
    ("video", &["avi", "m4v", "mkv", "mov", "mp4", "webm", "wmv"]),
    ("vs_sln", &["sln"]),
    ("vs_suo", &["suo"]),
    ("vue", &["vue"]),
    ("vyper", &["vy", "vyi"]),
    ("wgsl", &["wgsl"]),
    ("word", &["doc", "docx"]),
    ("yaml", &["yaml", "yml"]),
    ("zig", &["zig"]),
];

/// A mapping of a file type identifier to its corresponding icon.
const FILE_ICONS: &[(&str, &str)] = &[
    ("astro", "icons/file_icons/astro.svg"),
    ("audio", "icons/file_icons/seti/audio.svg"),
    ("ballerina", "icons/file_icons/ballerina.svg"),
    ("bicep", "icons/file_icons/seti/bicep.svg"),
    ("bun", "icons/file_icons/bun.svg"),
    ("c", "icons/file_icons/seti/c.svg"),
    ("c_header", "icons/file_icons/seti/c_1.svg"),
    ("cairo", "icons/file_icons/cairo.svg"),
    ("changelog", "icons/file_icons/seti/clock.svg"),
    ("code", "icons/file_icons/seti/default.svg"),
    ("coffeescript", "icons/file_icons/seti/coffee.svg"),
    ("cpp", "icons/file_icons/seti/cpp.svg"),
    ("cpp_header", "icons/file_icons/seti/cpp_1.svg"),
    ("crystal", "icons/file_icons/seti/crystal.svg"),
    ("csharp", "icons/file_icons/seti/c_sharp.svg"),
    ("csproj", "icons/file_icons/seti/default.svg"),
    ("css", "icons/file_icons/seti/css.svg"),
    ("csv", "icons/file_icons/seti/csv.svg"),
    ("cue", "icons/file_icons/seti/default.svg"),
    ("dart", "icons/file_icons/seti/dart.svg"),
    ("default", "icons/file_icons/seti/default.svg"),
    ("diff", "icons/file_icons/seti/default.svg"),
    ("docker", "icons/file_icons/seti/docker.svg"),
    ("docker_compose", "icons/file_icons/seti/docker_3.svg"),
    ("docker_ignore", "icons/file_icons/seti/docker_1.svg"),
    ("document", "icons/file_icons/seti/default.svg"),
    ("editorconfig", "icons/file_icons/editorconfig.svg"),
    ("elixir", "icons/file_icons/seti/elixir.svg"),
    ("elm", "icons/file_icons/seti/elm.svg"),
    ("erlang", "icons/file_icons/erlang.svg"),
    ("eslint", "icons/file_icons/seti/eslint.svg"),
    ("font", "icons/file_icons/seti/font.svg"),
    ("fsharp", "icons/file_icons/seti/f_sharp.svg"),
    ("fsproj", "icons/file_icons/seti/default.svg"),
    ("gitlab", "icons/file_icons/seti/gitlab.svg"),
    ("gleam", "icons/file_icons/gleam.svg"),
    ("go", "icons/file_icons/seti/go2.svg"),
    ("graphql", "icons/file_icons/seti/graphql.svg"),
    ("haskell", "icons/file_icons/seti/haskell.svg"),
    ("hcl", "icons/file_icons/hcl.svg"),
    ("helm", "icons/file_icons/helm.svg"),
    ("heroku", "icons/file_icons/seti/heroku.svg"),
    ("html", "icons/file_icons/seti/html_3.svg"),
    ("image", "icons/file_icons/seti/image.svg"),
    ("ipynb", "icons/file_icons/seti/notebook.svg"),
    ("java", "icons/file_icons/seti/java.svg"),
    ("javascript", "icons/file_icons/seti/javascript.svg"),
    ("json", "icons/file_icons/seti/json.svg"),
    ("julia", "icons/file_icons/seti/julia.svg"),
    ("kdl", "icons/file_icons/kdl.svg"),
    ("kotlin", "icons/file_icons/seti/kotlin.svg"),
    ("license", "icons/file_icons/seti/license.svg"),
    ("lock", "icons/file_icons/seti/default.svg"),
    ("log", "icons/file_icons/seti/default.svg"),
    ("lua", "icons/file_icons/seti/lua.svg"),
    ("luau", "icons/file_icons/luau.svg"),
    ("makefile", "icons/file_icons/seti/makefile.svg"),
    ("markdown", "icons/file_icons/seti/markdown.svg"),
    ("metal", "icons/file_icons/metal.svg"),
    ("nim", "icons/file_icons/seti/nim.svg"),
    ("nix", "icons/file_icons/nix.svg"),
    ("ocaml", "icons/file_icons/seti/ocaml.svg"),
    ("odin", "icons/file_icons/odin.svg"),
    ("pdf", "icons/file_icons/seti/pdf.svg"),
    ("phoenix", "icons/file_icons/phoenix.svg"),
    ("php", "icons/file_icons/seti/php.svg"),
    ("prettier", "icons/file_icons/prettier.svg"),
    ("prisma", "icons/file_icons/seti/prisma.svg"),
    ("puppet", "icons/file_icons/seti/puppet.svg"),
    ("python", "icons/file_icons/seti/python.svg"),
    ("r", "icons/file_icons/seti/r.svg"),
    ("react", "icons/file_icons/seti/react.svg"),
    ("readme", "icons/file_icons/seti/info.svg"),
    ("roc", "icons/file_icons/roc.svg"),
    ("ruby", "icons/file_icons/seti/ruby.svg"),
    ("rust", "icons/file_icons/seti/rust.svg"),
    ("sass", "icons/file_icons/seti/sass.svg"),
    ("scala", "icons/file_icons/seti/scala.svg"),
    ("settings", "icons/file_icons/seti/config.svg"),
    ("solidity", "icons/file_icons/seti/ethereum.svg"),
    ("spreadsheet", "icons/file_icons/seti/xls.svg"),
    ("storage", "icons/file_icons/seti/db.svg"),
    ("stylelint", "icons/file_icons/seti/stylelint.svg"),
    ("surrealql", "icons/file_icons/surrealql.svg"),
    ("svelte", "icons/file_icons/seti/svelte.svg"),
    ("svg", "icons/file_icons/seti/svg.svg"),
    ("swift", "icons/file_icons/seti/swift.svg"),
    ("tcl", "icons/file_icons/tcl.svg"),
    ("template", "icons/file_icons/seti/xml.svg"),
    ("terminal", "icons/file_icons/seti/shell.svg"),
    ("terraform", "icons/file_icons/seti/terraform.svg"),
    ("todo", "icons/file_icons/seti/todo.svg"),
    ("toml", "icons/file_icons/seti/config.svg"),
    ("tsconfig", "icons/file_icons/seti/tsconfig.svg"),
    ("typescript", "icons/file_icons/seti/typescript.svg"),
    ("v", "icons/file_icons/v.svg"),
    ("vbproj", "icons/file_icons/seti/default.svg"),
    ("vcs", "icons/file_icons/seti/git.svg"),
    ("video", "icons/file_icons/seti/video.svg"),
    ("vs_sln", "icons/file_icons/seti/default.svg"),
    ("vs_suo", "icons/file_icons/seti/default.svg"),
    ("vue", "icons/file_icons/seti/vue.svg"),
    ("vyper", "icons/file_icons/vyper.svg"),
    ("wgsl", "icons/file_icons/wgsl.svg"),
    ("word", "icons/file_icons/seti/word.svg"),
    ("yaml", "icons/file_icons/seti/yml.svg"),
    ("yarn", "icons/file_icons/seti/yarn.svg"),
    ("zig", "icons/file_icons/seti/zig.svg"),
];

/// Seti UI's glyph colors for the default icon theme, as `(icon path, dark, light)`.
///
/// Icons are drawn as single-color masks, so the per-file color that Seti
/// carries in its font theme lives here instead of in the SVGs.
const FILE_ICON_COLORS: &[(&str, u32, u32)] = &[
    ("icons/file_icons/seti/audio.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/bicep.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/c.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/c_1.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/c_sharp.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/clock.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/coffee.svg", 0xcbcb41, 0xb7b73b),
    ("icons/file_icons/seti/config.svg", 0x6d8086, 0x627379),
    ("icons/file_icons/seti/cpp.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/cpp_1.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/crystal.svg", 0xd4d7d6, 0xbfc2c1),
    ("icons/file_icons/seti/css.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/csv.svg", 0x8dc149, 0x7fae42),
    ("icons/file_icons/seti/dart.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/db.svg", 0xf55385, 0xdd4b78),
    ("icons/file_icons/seti/default.svg", 0xd4d7d6, 0xbfc2c1),
    ("icons/file_icons/seti/docker.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/docker_1.svg", 0x4d5a5e, 0x455155),
    ("icons/file_icons/seti/docker_3.svg", 0xf55385, 0xdd4b78),
    ("icons/file_icons/seti/elixir.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/elm.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/eslint.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/ethereum.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/f_sharp.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/font.svg", 0xcc3e44, 0xb8383d),
    ("icons/file_icons/seti/git.svg", 0x41535b, 0x3b4b52),
    ("icons/file_icons/seti/gitlab.svg", 0xe37933, 0xcc6d2e),
    ("icons/file_icons/seti/go2.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/graphql.svg", 0xf55385, 0xdd4b78),
    ("icons/file_icons/seti/haskell.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/heroku.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/html_3.svg", 0xe37933, 0xcc6d2e),
    ("icons/file_icons/seti/image.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/info.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/java.svg", 0xcc3e44, 0xb8383d),
    ("icons/file_icons/seti/javascript.svg", 0xcbcb41, 0xb7b73b),
    ("icons/file_icons/seti/json.svg", 0xcbcb41, 0xb7b73b),
    ("icons/file_icons/seti/julia.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/kotlin.svg", 0xe37933, 0xcc6d2e),
    ("icons/file_icons/seti/license.svg", 0xcbcb41, 0xb7b73b),
    ("icons/file_icons/seti/lua.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/makefile.svg", 0xe37933, 0xcc6d2e),
    ("icons/file_icons/seti/markdown.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/nim.svg", 0xcbcb41, 0xb7b73b),
    ("icons/file_icons/seti/notebook.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/ocaml.svg", 0xe37933, 0xcc6d2e),
    ("icons/file_icons/seti/pdf.svg", 0xcc3e44, 0xb8383d),
    ("icons/file_icons/seti/php.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/prisma.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/puppet.svg", 0xcbcb41, 0xb7b73b),
    ("icons/file_icons/seti/python.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/r.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/react.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/ruby.svg", 0xcc3e44, 0xb8383d),
    ("icons/file_icons/seti/rust.svg", 0x6d8086, 0x627379),
    ("icons/file_icons/seti/sass.svg", 0xf55385, 0xdd4b78),
    ("icons/file_icons/seti/scala.svg", 0xcc3e44, 0xb8383d),
    ("icons/file_icons/seti/shell.svg", 0x8dc149, 0x7fae42),
    ("icons/file_icons/seti/stylelint.svg", 0xd4d7d6, 0xbfc2c1),
    ("icons/file_icons/seti/svelte.svg", 0xcc3e44, 0xb8383d),
    ("icons/file_icons/seti/svg.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/swift.svg", 0xe37933, 0xcc6d2e),
    ("icons/file_icons/seti/terraform.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/todo.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/tsconfig.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/typescript.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/video.svg", 0xf55385, 0xdd4b78),
    ("icons/file_icons/seti/vue.svg", 0x8dc149, 0x7fae42),
    ("icons/file_icons/seti/word.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/xls.svg", 0x8dc149, 0x7fae42),
    ("icons/file_icons/seti/xml.svg", 0xe37933, 0xcc6d2e),
    ("icons/file_icons/seti/yarn.svg", 0x519aba, 0x498ba7),
    ("icons/file_icons/seti/yml.svg", 0xa074c4, 0x9068b0),
    ("icons/file_icons/seti/zig.svg", 0xe37933, 0xcc6d2e),
];

/// Returns the color the default icon theme gives the file icon at `icon_path`,
/// or `None` for icons that have no color of their own (including every icon
/// from other icon themes), which should keep their usual icon color.
pub fn file_icon_color(icon_path: &str, appearance: Appearance) -> Option<Hsla> {
    FILE_ICON_COLORS
        .iter()
        .find(|(path, _, _)| *path == icon_path)
        .map(|(_, dark, light)| {
            let hex = match appearance {
                Appearance::Dark => *dark,
                Appearance::Light => *light,
            };
            gpui::rgb(hex).into()
        })
}

/// Returns a mapping of file associations to icon keys.
fn icon_keys_by_association(
    associations_by_icon_key: &[(&str, &[&str])],
) -> HashMap<String, String> {
    let mut icon_keys_by_association = HashMap::default();
    for (icon_key, associations) in associations_by_icon_key {
        for association in *associations {
            icon_keys_by_association.insert(association.to_string(), icon_key.to_string());
        }
    }

    icon_keys_by_association
}

/// The name of the default icon theme.
pub const DEFAULT_ICON_THEME_NAME: &str = "Zed (Default)";

static DEFAULT_ICON_THEME: LazyLock<Arc<IconTheme>> = LazyLock::new(|| {
    Arc::new(IconTheme {
        id: "zed".into(),
        name: DEFAULT_ICON_THEME_NAME.into(),
        appearance: Appearance::Dark,
        directory_icons: DirectoryIcons {
            collapsed: Some("icons/file_icons/folder.svg".into()),
            expanded: Some("icons/file_icons/folder_open.svg".into()),
        },
        named_directory_icons: HashMap::default(),
        chevron_icons: ChevronIcons {
            collapsed: Some("icons/file_icons/chevron_right.svg".into()),
            expanded: Some("icons/file_icons/chevron_down.svg".into()),
        },
        file_stems: icon_keys_by_association(FILE_STEMS_BY_ICON_KEY),
        file_suffixes: icon_keys_by_association(FILE_SUFFIXES_BY_ICON_KEY),
        file_icons: HashMap::from_iter(FILE_ICONS.iter().map(|(ty, path)| {
            (
                ty.to_string(),
                IconDefinition {
                    path: (*path).into(),
                },
            )
        })),
    })
});

/// Returns the default icon theme.
pub fn default_icon_theme() -> Arc<IconTheme> {
    DEFAULT_ICON_THEME.clone()
}
