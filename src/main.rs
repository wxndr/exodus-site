mod mods;

use maud::{html, Markup, DOCTYPE};
use std::{fs, io, path::Path};

const SITE: &str = "Exodus PvE";
// TODO: replace with the real Discord invite link.
const DISCORD_URL: &str = "#contact";
const KOFI_URL: &str = "https://ko-fi.com/wxndr";

fn main() -> io::Result<()> {
    let out = Path::new("dist");
    fs::create_dir_all(out)?;
    fs::write(out.join("index.html"), page().into_string())?;
    copy_dir(Path::new("static"), &out.join("assets"))?;
    println!("built dist/index.html");
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    if !from.exists() {
        return Ok(());
    }
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

fn page() -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (SITE) " | Arma Reforger Community Server" }
                meta name="description" content="Exodus PvE is a community Arma Reforger server. Server info, rules, and our monetization plan.";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Poppins:wght@400;500;600;700&display=swap";
                link rel="stylesheet" href="style.css";
            }
            body {
                (hero())
                div class="fixed inset-0 -z-10 bg-ink bg-cover bg-center blur-2xl brightness-[.22]"
                    style="background-image:url(assets/bg.jpg)" aria-hidden="true" {}
                main class="mx-auto w-full max-w-[1800px] px-6 pb-12 md:px-16" {
                    (about())
                    (server())
                    (rules())
                    (monetization())
                    (mods())
                    (contact())
                }
                footer class="px-4 py-12 text-center text-xs leading-relaxed text-ash" {
                    p {
                        (SITE) " is a community server and is not affiliated with or endorsed by Bohemia Interactive. "
                        "Arma Reforger is a trademark of Bohemia Interactive a.s."
                    }
                }
            }
        }
    }
}

fn hero() -> Markup {
    html! {
        section class="relative flex min-h-screen items-center justify-center overflow-hidden" id="top" {
            (nav())
            // Blurred background image only; the logo above it stays sharp.
            div class="absolute -inset-10 scale-105 bg-ink bg-cover bg-center blur-[14px] brightness-[.55]"
                style="background-image:url(assets/bg.jpg),radial-gradient(ellipse at 30% 20%,#3a4a35 0%,#1b231a 45%,#0f1113 100%)" aria-hidden="true" {}
            div class="absolute inset-0 bg-[radial-gradient(ellipse_at_center,transparent_30%,rgba(0,0,0,.6)_100%)]" aria-hidden="true" {}
            img class="relative motion-safe:animate-float max-h-[70vh] w-[min(80vw,900px)] object-contain"
                src="assets/logo.png" alt=(SITE)
                onerror="this.replaceWith(Object.assign(document.createElement('h1'),{className:'relative font-display text-6xl md:text-8xl font-bold tracking-[.15em] text-amber',textContent:'EXODUS PVE'}))";
            a class="absolute bottom-6 left-1/2 -translate-x-1/2 text-3xl text-white/70 hover:text-white"
                href="#server" aria-label="Scroll to server information" { "↓" }
        }
    }
}

fn nav() -> Markup {
    let links = [
        ("#top", "Home"),
        ("#rules", "Rules"),
        (DISCORD_URL, "Discord"),
    ];
    html! {
        header class="absolute inset-x-0 top-0 z-10 flex flex-wrap justify-center gap-x-8 gap-y-2 px-4 py-6" {
            @for (href, label) in links {
                a class="font-display text-lg uppercase tracking-[.25em] text-white/80 transition-colors hover:text-amber" href=(href) { (label) }
            }
        }
    }
}

fn section(id: &str, eyebrow: &str, title: &str, body: Markup) -> Markup {
    html! {
        section id=(id) class="grid gap-8 border-t border-white/10 py-16 lg:grid-cols-[320px_1fr] lg:gap-20" {
            div {
                p class="mb-2 text-xs font-semibold uppercase tracking-[.3em] text-amber" { (eyebrow) }
                h2 class="text-3xl font-bold tracking-tight md:text-4xl" { (title) }
            }
            div { (body) }
        }
    }
}

fn draft(text: &str) -> Markup {
    html! { p class="mb-6 text-sm font-semibold text-amber" { (text) } }
}

fn about() -> Markup {
    let steps = [
        ("Gear Up", "Start with the essentials, hit early loot routes, and bank your cash through safe-zone ATMs."),
        ("Clear High-Stakes AI Mission Sectors", "Push fortified AI sectors, roaming patrols, C-130 airdrops, and tiered keycard bunker runs (Green > Yellow > Purple > Red > Orange > Black / White)."),
        ("Scavenge Rare Military Loot", "Recover high-end weapons, armor, medical supplies, base-building materials, and security keys across military zones."),
        ("Trade at the Safezone", "Buy and sell gear, manage your persistent vehicle garage, use your virtual stash, and exchange keys cleanly."),
        ("Survive the Infected Horde", "Fight relentless zombie hordes and special infected alongside your squad."),
    ];
    section("about", "About", "About Exodus", html! {
        p class="mb-10 max-w-5xl text-lg leading-relaxed text-bone/90" {
            "Exodus is a custom-engineered Arma Reforger co-op PvE survival server inspired by Arma 3 Exile. "
            "It is built from the ground up for squad coordination, progression, and zero-griefing survival across Everon."
        }
        h3 class="mb-2 text-sm font-semibold uppercase tracking-[.25em] text-ash" { "The core experience" }
        ol class="mb-12 divide-y divide-white/10 border-y border-white/10" {
            @for (i, (title, text)) in steps.iter().enumerate() {
                li class="grid gap-1 py-5 md:grid-cols-[60px_320px_1fr] md:gap-6" {
                    span class="text-sm font-bold text-amber" { (format!("{:02}", i + 1)) }
                    span class="font-semibold" { (title) }
                    span class="text-ash" { (text) }
                }
            }
        }
        h3 class="mb-2 text-sm font-semibold uppercase tracking-[.25em] text-ash" { "Built for zero-griefing co-op" }
        p class="mb-12 max-w-5xl text-bone/90" {
            "Full progression across persistent characters, banking, garages, recovery graves, base building, fast travel, "
            "and the XM8 survivor tablet, with strictly PvE rules: no PvP, no KOS, no stealing or base raiding."
        }
        h3 class="mb-2 text-sm font-semibold uppercase tracking-[.25em] text-ash" { "Server staff" }
        dl class="divide-y divide-white/10 border-y border-white/10" {
            div class="grid gap-1 py-4 md:grid-cols-[260px_1fr] md:gap-6" { dt class="text-ash" { "Owner / Creator" } dd class="font-semibold" { "wxndr" } }
            div class="grid gap-1 py-4 md:grid-cols-[260px_1fr] md:gap-6" { dt class="text-ash" { "Administration" } dd class="font-semibold" { "LexiPaws" } }
        }
        p class="mt-4 text-sm text-ash" { "More staff will be added once staff applications open and community activity grows." }
    })
}

fn server() -> Markup {
    let servers = [
        ("Exodus PvE | Zimnitrita", "107.172.136.16:2001"),
        ("Exodus PvE | Everon", "107.172.136.16:2002"),
    ];
    let steps = [
        "Open Arma Reforger and go to the Server Browser.",
        "Search for \"Exodus PvE\".",
        "Join. Required mods download automatically the first time.",
    ];
    section("server", "Servers", "Join Exodus", html! {
        div class="divide-y divide-white/10 border-y border-white/10" {
            div class="hidden gap-6 py-3 text-xs uppercase tracking-widest text-ash md:grid md:grid-cols-[1fr_240px_160px_160px]" {
                span { "Server" } span { "Address" } span { "Region" } span { "Anti-cheat" }
            }
            @for (name, addr) in servers {
                div class="grid gap-1 py-5 md:grid-cols-[1fr_240px_160px_160px] md:gap-6" {
                    span class="font-semibold" { (name) }
                    span class="font-mono text-amber" { (addr) }
                    span class="text-ash" { "North America" }
                    span class="text-ash" { "BattlEye" }
                }
            }
        }
        h3 class="mb-2 mt-12 text-sm font-semibold uppercase tracking-[.25em] text-ash" { "How to join" }
        ol class="divide-y divide-white/10 border-y border-white/10" {
            @for (i, step) in steps.iter().enumerate() {
                li class="grid gap-1 py-4 md:grid-cols-[60px_1fr] md:gap-6" {
                    span class="text-sm font-bold text-amber" { (format!("{:02}", i + 1)) }
                    span { (step) }
                }
            }
        }
    })
}

fn rules() -> Markup {
    let rules = [
        ("Be Respectful", "Treat other survivors with respect. We've got a zero-tolerance policy for racism, hate speech, or being a jerk."),
        ("Join the Discord", "It's best to be in our Discord to stay up to date with rules, events, and announcements. Whilst this isn't a strict requirement, it's highly recommended."),
        ("PvE Focus", "Exodus is all about surviving the world together. Work with other players to take down the infected and AI whenever you can. There's zero reason to cause drama or problems that make others' experience worse."),
        ("No PvP", "Player vs. Player (PvP) and Killing on Sight (KOS) are strictly not active on the server."),
        ("Respect the Loot", "Don't steal from other players, raid their bases, or take their cars. We're all fighting the same zombies and bandits!"),
        ("Vehicles & Helis", "Always park your ride in a garage before a server restart. This isn't required, but vehicles left out in the open might get cleaned up to save server resources during rare optimization periods, so it's better not to risk losing them."),
        ("Fair Play", "Hackers are banned on sight. Don't use any software that gives you an unfair advantage."),
        ("Getting Help", "We only compensate for game-breaking bugs if you have video or screenshot evidence. Videos are the most reliable, so record your sessions to avoid undocumented losses."),
        ("Bug Reports Earn Rewards", "Report bugs in Discord with clear steps and evidence. Verified reports can earn in-game rewards. Do not exploit bugs while waiting for a fix."),
        ("Respect the Safezone", "Keep traders, roads and entrances clear. No vehicle theft, harassment or disruptive behavior."),
        ("First Come, First Served", "The first player at a mission, loot site or encounter has priority. Do not interfere or take their rewards without permission. If it's occupied, move on. Ignoring this rule can result in a warning or ban."),
        ("Warnings & Bans", "Violations may result in warnings or bans. Serious or repeated abuse may lead to an immediate ban."),
    ];
    section("rules", "Rules", "Server & Discord rules", html! {
        p class="mb-8 max-w-5xl text-ash" {
            "Surviving Exodus starts with clear expectations. Read through every rule below before hopping onto the server. "
            "All community members and survivors are expected to follow them."
        }
        ol class="divide-y divide-white/10 border-y border-white/10" {
            @for (i, (title, text)) in rules.iter().enumerate() {
                li class="grid gap-1 py-5 md:grid-cols-[60px_300px_1fr] md:gap-6" {
                    span class="text-sm font-bold text-amber" { (format!("{:02}", i + 1)) }
                    span class="font-semibold" { (title) }
                    span class="text-ash" { (text) }
                }
            }
        }
        p class="mt-6 text-bone/90" {
            "Need help or found a bug? Open a support ticket or post in #bugs with clear steps and video or screenshot proof."
        }
    })
}

fn monetization() -> Markup {
    let perks: [(&str, &str, bool); 7] = [
        ("Supporter role and badge on Discord", "Outside the game", false),
        ("Supporter chat and voice lounge", "Outside the game", false),
        ("Behind-the-scenes development updates", "Outside the game", false),
        ("Name on the supporters list", "Outside the game", false),
        ("Priority queue / reserved slot (limited number)", "In game", true),
        ("Custom name colour, tag or chat prefix", "In game", true),
        ("Skins and retextures with identical stats and no camouflage advantage", "In game", true),
    ];
    section("monetization", "Support", "Supporting the server", html! {
        div class="mb-8 border-l-4 border-amber bg-amber/10 px-6 py-5" {
            p class="font-semibold" { "Nothing on this server can be bought to gain a gameplay advantage." }
            p class="mt-1 text-sm text-ash" {
                "Supporter perks are either outside the game or purely cosmetic, in line with the "
                "Bohemia Interactive Server Monetization Rules. Support helps cover hosting costs."
            }
        }
        div class="mb-8 flex flex-wrap items-baseline gap-x-6 gap-y-1 border-y border-white/10 py-6" {
            span class="text-4xl font-bold text-amber" { "$5.00 USD" }
            span class="text-ash" { "minimum. There is no fixed price: give what you like from there. Every supporter gets the same perks." }
        }
        (draft("DRAFT: perks are proposals. In-game perks are pending Bohemia approval."))
        div class="divide-y divide-white/10 border-y border-white/10" {
            @for (perk, kind, pending) in perks {
                div class="grid gap-1 py-4 md:grid-cols-[1fr_220px_240px] md:gap-8" {
                    span class="font-semibold" { (perk) }
                    span class="text-ash" { (kind) }
                    @if pending {
                        span class="text-xs uppercase tracking-widest text-ash md:text-right" { "Pending Bohemia approval" }
                    } @else { span {} }
                }
            }
        }
        div class="mt-8 flex flex-wrap items-center gap-4" {
            a class="rounded-full bg-amber px-8 py-3 text-sm font-semibold text-ink transition-colors hover:bg-amber-hi" href=(KOFI_URL) target="_blank" rel="noopener" { "Support on Ko-fi" }
            span class="text-sm text-ash" { "Payments are processed by Ko-fi." }
        }
        p class="mt-4 text-sm text-ash" {
            "TODO: refund policy, what happens if a perk is removed, how to cancel."
        }
    })
}

fn mods() -> Markup {
    section("mods", "Mods", "Third-party mods", html! {
        p class="mb-6 max-w-5xl text-ash" {
            "Every mod on a monetized server needs permission from its author, or a licence that allows monetized use. "
            "Both servers run the same " (mods::MODS.len()) " Workshop mods."
        }
        (draft("DRAFT: authors and permission links still need to be added for every mod."))
        details class="border-y border-white/10" {
            summary class="cursor-pointer py-4 font-semibold text-amber hover:text-amber-hi" { "Show full mod list (" (mods::MODS.len()) ")" }
            div class="overflow-x-auto pb-4" {
                table class="w-full text-left text-sm" {
                    thead { tr class="border-b border-white/10 text-ash" {
                        th class="py-3 pr-4 font-semibold" { "#" }
                        th class="py-3 pr-4 font-semibold" { "Mod" }
                        th class="py-3 pr-4 font-semibold" { "Version" }
                        th class="py-3 pr-4 font-semibold" { "Workshop" }
                        th class="py-3 pr-4 font-semibold" { "Author" }
                        th class="py-3 font-semibold" { "Monetization permission" }
                    } }
                    tbody {
                        @for (i, (name, version, id)) in mods::MODS.iter().enumerate() {
                            tr class="border-b border-white/5" {
                                td class="py-2 pr-4 text-ash" { (i + 1) }
                                td class="py-2 pr-4" { (name) }
                                td class="py-2 pr-4 text-ash" { (version) }
                                td class="py-2 pr-4" {
                                    a class="text-amber hover:text-amber-hi" href={"https://reforger.armaplatform.com/workshop/" (id)} { (id) }
                                }
                                td class="py-2 pr-4 text-ash" { "TODO" }
                                td class="py-2 text-ash" { "TODO" }
                            }
                        }
                    }
                }
            }
        }
    })
}

fn contact() -> Markup {
    section("contact", "Contact", "Get in touch", html! {
        p class="mb-6 max-w-5xl text-ash" { "Questions, appeals or monetization enquiries: join the Discord or open a support ticket there." }
        div class="flex flex-wrap gap-3" {
            a class="rounded-full bg-amber px-8 py-3 text-sm font-semibold text-ink transition-colors hover:bg-amber-hi" href=(DISCORD_URL) { "Join the Discord" }
        }
        p class="mt-6 text-sm text-ash" { "TODO: contact email for Bohemia and business enquiries." }
    })
}
