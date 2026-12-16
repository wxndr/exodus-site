mod mods;

use maud::{html, Markup, DOCTYPE};
use std::{fs, io, path::Path};

const SITE: &str = "Exodus PvE";
const DISCORD_URL: &str = "https://discord.gg/8bEUf6ux5y";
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
                meta name="description" content="Exodus PvE is an Arma 3 Exile-inspired co-op PvE survival server for Arma Reforger. Traders, missions, zombies, helicopters and armor. Server info, rules and support.";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Poppins:wght@400;500;600;700&display=swap";
                link rel="stylesheet" href="style.css";
            }
            body {
                (hero())
                div class="fixed inset-0 -z-10 bg-ink bg-cover bg-center blur-2xl brightness-[.22]"
                    style="background-image:url(assets/community/hind-dusk.jpg)" aria-hidden="true" {}
                main class="mx-auto w-full max-w-[1800px] px-6 pb-12 md:px-16" {
                    (about())
                    (features())
                    (vehicles())
                    (gallery())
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

const HERO_SHOTS: [&str; 6] = [
    "ka52-ridge", "hinds-over-sea", "hind-dusk", "huey-patrol", "hind-golden-hour", "crash-site",
];

fn hero() -> Markup {
    html! {
        section class="relative flex min-h-screen items-center justify-center overflow-hidden bg-ink" id="top" {
            (nav())
            // Rotating community screenshots, crossfaded with CSS only.
            div class="absolute inset-0" aria-hidden="true" {
                @for (i, shot) in HERO_SHOTS.iter().enumerate() {
                    img class="absolute inset-0 h-full w-full object-cover motion-safe:animate-slide brightness-[.85]"
                        style=(format!("animation-delay:{}s;opacity:0", i as i32 * 7 - 2))
                        src=(format!("assets/community/{shot}.jpg")) alt="" loading=(if i == 0 { "eager" } else { "lazy" });
                }
            }
            div class="absolute inset-0 bg-[radial-gradient(ellipse_at_center,rgba(0,0,0,.1)_25%,rgba(0,0,0,.6)_100%)]" aria-hidden="true" {}
            div class="absolute inset-x-0 bottom-0 h-1/3 bg-gradient-to-t from-ink to-transparent" aria-hidden="true" {}
            div class="relative flex flex-col items-center px-6 text-center" {
                img class="max-h-[42vh] w-[min(80vw,720px)] object-contain drop-shadow-[0_4px_24px_rgba(0,0,0,.7)]"
                    src="assets/logo.png" alt=(SITE)
                    onerror="this.replaceWith(Object.assign(document.createElement('h1'),{className:'font-display text-6xl md:text-8xl font-bold tracking-[.15em] text-amber',textContent:'EXODUS PVE'}))";
                p class="mt-6 max-w-2xl text-lg font-medium text-white/90 drop-shadow md:text-xl" {
                    "Arma 3 Exile-inspired co-op PvE survival for Arma Reforger. Traders, missions, zombies, helicopters and armor."
                }
                p class="mt-3 inline-block rounded-full border border-amber/50 bg-black/40 px-4 py-1 text-xs font-semibold uppercase tracking-[.2em] text-amber" { "Beta" }
                div class="mt-8 flex flex-wrap justify-center gap-4" {
                    a class="rounded-full bg-amber px-8 py-3 text-sm font-semibold text-ink transition-colors hover:bg-amber-hi" href=(DISCORD_URL) target="_blank" rel="noopener" { "Join the Discord" }
                    a class="rounded-full border border-white/40 bg-black/30 px-8 py-3 text-sm font-semibold text-white backdrop-blur transition-colors hover:border-white" href="#server" { "How to join" }
                }
            }
            a class="absolute bottom-6 left-1/2 -translate-x-1/2 text-3xl text-white/70 hover:text-white"
                href="#about" aria-label="Scroll down" { "↓" }
        }
    }
}

fn nav() -> Markup {
    let links = [
        ("#top", "Home"),
        ("#features", "Features"),
        ("#gallery", "Gallery"),
        ("#server", "Servers"),
        ("#rules", "Rules"),
        ("#monetization", "Support"),
        (DISCORD_URL, "Discord"),
    ];
    html! {
        header class="absolute inset-x-0 top-0 z-10 flex flex-wrap justify-center gap-x-6 gap-y-2 bg-gradient-to-b from-black/60 to-transparent px-4 py-5" {
            @for (href, label) in links {
                a class="font-display text-sm uppercase tracking-[.2em] text-white/85 transition-colors hover:text-amber md:text-base" href=(href) { (label) }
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
        ("Deploy", "Pick one of 16 deployment points, or respawn where you died, at a bed, or at a random safe spot."),
        ("Gear up", "Buy from the safezone traders: roughly 2,000 items from pistols to armor, rated Common to Mythic. Bank your cash at ATMs."),
        ("Run missions", "Clear AI mission sites in ten difficulty tiers, plus event missions such as crash sites, boss hunts, convoys and C-130 airdrops."),
        ("Crack bunkers", "Fight through guards and a boss, breach the vault with a matching key, and loot the crates."),
        ("Take on the sky", "Armed AI helicopters patrol the map. Bring them down for a bounty of up to $75,000."),
        ("Come back from death", "Your gear drops in a grave. Claim it, or collect it from the Gear Recovery Officer in the safezone."),
    ];
    section("about", "About", "What is Exodus?", html! {
        p class="mb-4 max-w-5xl text-lg leading-relaxed text-bone/90" {
            "Exodus is a co-op PvE survival server for Arma Reforger, inspired by Arma 3 Exile. "
            "You work with a squad, earn money, and spend it on better gear and vehicles. Players cannot damage each other, so the threat is the infected and the AI."
        }
        p class="mb-10 max-w-5xl text-sm text-ash" {
            "Exodus is in beta. Expect bugs and ongoing fixes, and report issues on Discord."
        }
        h3 class="mb-2 text-sm font-semibold uppercase tracking-[.25em] text-ash" { "A typical run" }
        ol class="mb-12 divide-y divide-white/10 border-y border-white/10" {
            @for (i, (title, text)) in steps.iter().enumerate() {
                li class="grid gap-1 py-5 md:grid-cols-[60px_240px_1fr] md:gap-6" {
                    span class="text-sm font-bold text-amber" { (format!("{:02}", i + 1)) }
                    span class="font-semibold" { (title) }
                    span class="text-ash" { (text) }
                }
            }
        }
        h3 class="mb-2 text-sm font-semibold uppercase tracking-[.25em] text-ash" { "Server staff" }
        dl class="divide-y divide-white/10 border-y border-white/10" {
            div class="grid gap-1 py-4 md:grid-cols-[260px_1fr] md:gap-6" { dt class="text-ash" { "Owner / Creator" } dd class="font-semibold" { "wxndr" } }
            div class="grid gap-1 py-4 md:grid-cols-[260px_1fr] md:gap-6" { dt class="text-ash" { "Administration" } dd class="font-semibold" { "LexiPaws" } }
        }
        p class="mt-4 text-sm text-ash" { "More staff will be added once staff applications open and community activity grows." }
    })
}

fn features() -> Markup {
    let cards = [
        ("Mission sites", "Ten tiers of AI-held sites, from open scavenger camps and junkyard roadblocks up to walled depots, fortress strongholds and the Shadow Citadel. Better tiers pay and drop more."),
        ("Event missions", "Six event types: contested airdrop, crash site, boss hunt, contaminated cache, moving convoy and armored strongpoint. Convoy vehicles cannot be claimed and are salvage only."),
        ("Keyed bunkers", "Guards, a boss, a siren and loot crates behind a vault door. Keys come in seven colors, and the Key Exchange trader swaps 5 keys of one color for 1 of the next."),
        ("Armed AI helicopters", "One or two AI gunships patrol the map and go after real threats. They avoid safezones. A takedown pays up to $75,000 into your bank."),
        ("Roaming AI and infected", "Bandit, higher-level and Citadel patrols roam the map, along with infected hordes. Toxic gas zones hurt anyone without a gas mask."),
        ("Traders and economy", "The currency is in-game money only and cannot be bought. Sell prices are low on purpose, so missions are how you get ahead."),
        ("Garage and recovery", "Store vehicles in a persistent garage. Vehicles idle in a safezone are towed to it automatically. Die and your gear waits in a grave."),
        ("Base building", "Build with territory flags and code locks, using the Zimmerei building mod. Building is blocked in safezones, mission sites, military loot areas and towns."),
        ("Parties", "Private groups with invites, teammate map markers, and optional vehicle sharing that is off by default. Disconnecting holds your spot for 10 minutes."),
        ("XM8 tablet", "Open it with /xm8. Pages for objectives, party, vehicles, territory, key exchange rates, your profile and the rules."),
        ("Objectives", "66 one-time objectives, with up to two active at once. Rewards are paid into your bank."),
        ("Travel and home", "Use /safezone to teleport to a safezone (30 minute cooldown), or /home to your own territory flag (15 minutes). Both work on foot only."),
        ("Casino", "Blackjack, poker, roulette and slots in the safezone. The high-roller area unlocks for $500,000."),
        ("Persistent progress", "Inventory, bank, objectives, position and vehicles are saved between sessions."),
    ];
    section("features", "Features", "What you'll find on the server", html! {
        div class="grid gap-px overflow-hidden border border-white/10 bg-white/10 sm:grid-cols-2 xl:grid-cols-3" {
            @for (title, text) in cards {
                div class="bg-ink/90 p-6" {
                    h3 class="mb-2 font-semibold text-amber" { (title) }
                    p class="text-sm leading-relaxed text-ash" { (text) }
                }
            }
        }
        p class="mt-6 text-sm text-ash" {
            "Features and balance change often during beta. The Discord has the latest changes."
        }
    })
}

fn vehicles() -> Markup {
    let groups = [
        ("Helicopters", "Ka-52, Mi-24, Mi-8, Mi-1, AH-64D, AH-1S, AH-6M / MH-6M, UH-1H and UH-13, plus the VT-22 tiltrotor. Prices run from $350,000 up to $20 million."),
        ("Jets", "The AV-8B Harrier VTOL, sold by the Black Market."),
        ("Armor", "BMD-1/2, BMP-1/2/3, CV9035, Chieftain, FV4034 and Warrior, all from the Black Market."),
        ("Light and wheeled", "Buggies, muscle cars, UAZ, M998 and M1025, JLTVs with turret options, BRDM-2, BTR-70, K17 APCs, Gladiator and SUVs, and trucks."),
    ];
    section("vehicles", "Vehicles", "What you can drive and fly", html! {
        p class="mb-6 max-w-5xl text-ash" {
            "Vehicles are bought from traders with in-game money and kept in your garage. They can be sold back to the garage for 50% of the current price."
        }
        dl class="divide-y divide-white/10 border-y border-white/10" {
            @for (name, text) in groups {
                div class="grid gap-1 py-4 md:grid-cols-[200px_1fr] md:gap-6" {
                    dt class="font-semibold" { (name) }
                    dd class="text-ash" { (text) }
                }
            }
        }
    })
}

fn gallery() -> Markup {
    let shots = [
        ("hind-dusk", "Mi-24 at dusk"),
        ("ka52-ridge", "Ka-52 over the ridge"),
        ("hinds-over-sea", "Two Mi-24s over the coast"),
        ("crash-site", "A burning wreck"),
        ("huey-patrol", "UH-1H on patrol"),
        ("hind-golden-hour", "Mi-24 at golden hour"),
        ("huey-sunset", "UH-1H at sunset"),
        ("snipers-smoke", "Snipers in the smoke"),
    ];
    section("gallery", "Gallery", "From the server", html! {
        p class="mb-6 max-w-5xl text-ash" { "Screenshots taken in-game by our players. Click one to see it full size." }
        div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-4" {
            @for (i, (file, caption)) in shots.iter().enumerate() {
                a class=(if i == 0 { "group relative col-span-2 row-span-2 block overflow-hidden" } else { "group relative block overflow-hidden" })
                    href=(format!("assets/community/{file}.jpg")) target="_blank" rel="noopener" {
                    img class="aspect-video h-full w-full object-cover transition-transform duration-500 group-hover:scale-105"
                        src=(format!("assets/community/{file}.jpg")) alt=(caption) loading="lazy";
                    span class="absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/80 to-transparent px-3 pb-2 pt-8 text-xs text-white/90" { (caption) }
                }
            }
        }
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
        ("Vehicles & Helis", "Store your vehicles in your garage. Vehicles left idle in a safezone are towed to your garage after 45 minutes, and vehicles idle anywhere else are garaged after 48 hours."),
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
            "This is the list of Workshop mods the servers run (" (mods::MODS.len()) " at the time of the last update)."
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
            a class="rounded-full bg-amber px-8 py-3 text-sm font-semibold text-ink transition-colors hover:bg-amber-hi" href=(DISCORD_URL) target="_blank" rel="noopener" { "Join the Discord" }
        }
        p class="mt-6 text-sm text-ash" { "For Bohemia and business enquiries, open a support ticket in the Discord." }
    })
}
