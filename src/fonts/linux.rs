use std::process::Command;

use super::fontique::{Collection, FamilyId};

fn command_value(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    let value = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    (output.status.success() && !value.is_empty()).then_some(value)
}

// Pango descriptions can contain a multi-word family followed by style and size.
// Match the longest installed family instead of guessing where the style starts.
fn pango_family<'a>(description: &str, names: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    names
        .filter(|name| {
            description
                .get(..name.len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case(name))
                && description[name.len()..]
                    .chars()
                    .next()
                    .is_none_or(|next| next.is_whitespace() || next == ',')
        })
        .max_by_key(|name| name.len())
}

pub(super) fn preferred_family(collection: &mut Collection) -> Option<FamilyId> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| std::env::var("XDG_SESSION_DESKTOP"))
        .unwrap_or_default();
    if desktop
        .split(':')
        .any(|name| name.eq_ignore_ascii_case("kde") || name.eq_ignore_ascii_case("plasma"))
    {
        let args = [
            "--file",
            "kdeglobals",
            "--group",
            "General",
            "--key",
            "font",
        ];
        let value = command_value("kreadconfig6", &args)
            .or_else(|| command_value("kreadconfig5", &args))?;
        return collection
            .family_by_name(value.split(',').next()?.trim())
            .map(|family| family.id());
    }

    let schema = desktop.split(':').find_map(|name| {
        if name.eq_ignore_ascii_case("gnome") || name.eq_ignore_ascii_case("unity") {
            Some("org.gnome.desktop.interface")
        } else if name.eq_ignore_ascii_case("x-cinnamon") {
            Some("org.cinnamon.desktop.interface")
        } else if name.eq_ignore_ascii_case("mate") {
            Some("org.mate.interface")
        } else {
            None
        }
    })?;
    let value = command_value("gsettings", &["get", schema, "font-name"])?;
    let description = value.trim_matches(['\'', '"']).replace("\\'", "'");
    let name = pango_family(&description, collection.family_names())?.to_owned();
    collection.family_by_name(&name).map(|family| family.id())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_font_description_prefers_longest_whole_family() {
        let names = ["Noto Sans", "Noto Sans CJK SC", "Noto Sans CJK", "Inter"];
        assert_eq!(
            pango_family("Noto Sans CJK SC Semi-Bold 11.5", names.into_iter()),
            Some("Noto Sans CJK SC")
        );
        assert_eq!(pango_family("Interstate 10", names.into_iter()), None);
    }
}
