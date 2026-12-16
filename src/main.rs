mod mods;

use maud::{html, Markup, PreEscaped, DOCTYPE};
use std::{fs, io, path::Path};

const SITE: &str = "Exodus PvE";
const DISCORD_URL: &str = "https://discord.gg/8bEUf6ux5y";
const KOFI_URL: &str = "https://ko-fi.com/wxndr";
const REPO_URL: &str = "https://github.com/wxndr/exoduspve";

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

const SCRIPT: &str = r#"
(function(){
  var nav=document.querySelector('header.nav');
  function onScroll(){ nav.classList.toggle('scrolled', window.scrollY>40); }
  onScroll(); window.addEventListener('scroll',onScroll,{passive:true});
  document.querySelectorAll('[data-copy]').forEach(function(b){
    b.addEventListener('click',function(){
      navigator.clipboard.writeText(b.getAttribute('data-copy')).then(function(){
        var t=b.textContent; b.textContent='Copied'; setTimeout(function(){b.textContent=t;},1500);
      });
    });
  });
  if(!('IntersectionObserver' in window)||matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  var els=document.querySelectorAll('[data-r]');
  els.forEach(function(e){e.classList.add('reveal');});
  var io=new IntersectionObserver(function(entries){
    entries.forEach(function(en){ if(en.isIntersecting){ en.target.classList.add('in'); io.unobserve(en.target);} });
  },{rootMargin:'0px 0px -8% 0px'});
  els.forEach(function(e){io.observe(e);});
})();
"#;

fn page() -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (SITE) " | Arma Reforger Community Server" }
                meta name="description" content="Exodus PvE is an Arma 3 Exile-inspired co-op PvE survival server for Arma Reforger. Traders, missions, zombies, helicopters and armor. Server info, rules and support.";
                meta property="og:title" content="Exodus PvE";
                meta property="og:description" content="Arma 3 Exile-inspired co-op PvE survival for Arma Reforger.";
                meta property="og:image" content="assets/community/ka52-ridge.jpg";
                link rel="preconnect" href="https://fonts.googleapis.com";
                link rel="preconnect" href="https://fonts.gstatic.com" crossorigin;
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Poppins:wght@400;500;600;700&display=swap";
                link rel="stylesheet" href="style.css";
            }
            body {
                (nav())
                (hero())
                (stats())
                main {
                    (about())
                    (features())
                    (vehicles())
                    (gallery())
                    (server())
                    (rules())
                    (monetization())
                    (mods())
                }
                (cta())
                (footer())
                script { (PreEscaped(SCRIPT)) }
            }
        }
    }
}

const HERO_SHOTS: [&str; 6] = [
    "ka52-ridge", "snipers-smoke", "crash-site", "hind-dusk", "huey-sunset", "hinds-over-sea",
];

fn nav() -> Markup {
    let links = [
        ("#about", "About"),
        ("#features", "Features"),
        ("#gallery", "Gallery"),
        ("#server", "Servers"),
        ("#rules", "Rules"),
        ("#monetization", "Support"),
    ];
    html! {
        header class="nav fixed inset-x-0 top-0 z-50 transition-all duration-300" {
            div class="mx-auto flex max-w-6xl items-center justify-between gap-6 px-6 py-4" {
                a class="font-display text-lg font-bold tracking-[.18em] text-white" href="#top" { "EXODUS" span class="text-amber" { " PVE" } }
                nav class="hidden items-center gap-7 md:flex" {
                    @for (href, label) in links {
                        a class="text-sm font-medium text-white/80 transition-colors hover:text-amber" href=(href) { (label) }
                    }
                }
                a class="rounded-full bg-amber px-5 py-2 text-sm font-semibold text-ink transition-colors hover:bg-amber-hi" href=(DISCORD_URL) target="_blank" rel="noopener" { "Join Discord" }
            }
        }
    }
}

fn hero() -> Markup {
    html! {
        section class="relative flex min-h-screen items-center justify-center overflow-hidden bg-ink" id="top" {
            // Rotating community screenshots, crossfaded with CSS only.
            div class="absolute inset-0" aria-hidden="true" {
                @for (i, shot) in HERO_SHOTS.iter().enumerate() {
                    img class="absolute inset-0 h-full w-full object-cover motion-safe:animate-slide brightness-[.8]"
                        style=(format!("animation-delay:{}s;opacity:0", i as i32 * 7 - 2))
                        src=(format!("assets/community/{shot}.jpg")) alt="" loading=(if i == 0 { "eager" } else { "lazy" });
                }
            }
            div class="absolute inset-0 bg-[radial-gradient(ellipse_at_center,rgba(0,0,0,.2)_20%,rgba(0,0,0,.7)_100%)]" aria-hidden="true" {}
            div class="absolute inset-x-0 bottom-0 h-1/3 bg-gradient-to-t from-ink to-transparent" aria-hidden="true" {}
            div class="relative flex flex-col items-center px-6 pt-16 text-center" {
                img class="max-h-[38vh] w-[min(80vw,680px)] object-contain drop-shadow-[0_4px_24px_rgba(0,0,0,.7)]"
                    src="assets/logo.png" alt=(SITE)
                    onerror="this.replaceWith(Object.assign(document.createElement('h1'),{className:'font-display text-6xl md:text-8xl font-bold tracking-[.15em] text-amber',textContent:'EXODUS PVE'}))";
                p class="mt-7 max-w-2xl text-lg font-medium text-white/90 drop-shadow md:text-xl" {
                    "Arma 3 Exile-inspired co-op PvE survival for Arma Reforger. Traders, missions, zombies, helicopters and armor."
                }
                div class="mt-8 flex flex-wrap items-center justify-center gap-4" {
                    a class="rounded-full bg-amber px-8 py-3 text-sm font-semibold text-ink transition-colors hover:bg-amber-hi" href="#server" { "How to join" }
                    a class="rounded-full border border-white/40 bg-black/30 px-8 py-3 text-sm font-semibold text-white backdrop-blur transition-colors hover:border-white" href=(DISCORD_URL) target="_blank" rel="noopener" { "Join the Discord" }
                }
                p class="mt-6 text-xs font-semibold uppercase tracking-[.25em] text-amber" { "Now in beta" }
            }
            a class="absolute bottom-6 left-1/2 -translate-x-1/2 text-2xl text-white/60 hover:text-white"
                href="#about" aria-label="Scroll down" { "↓" }
        }
    }
}

fn stats() -> Markup {
    let items = [
        ("10", "mission tiers"),
        ("6", "event types"),
        ("~2,000", "trader items"),
        ("66", "objectives"),
        ("2", "servers"),
    ];
    html! {
        div class="border-y border-white/10 bg-panel/60" {
            div class="mx-auto grid max-w-6xl grid-cols-2 gap-y-8 px-6 py-10 text-center md:grid-cols-5" {
                @for (n, label) in items {
                    div data-r="" {
                        p class="text-3xl font-bold text-amber md:text-4xl" { (n) }
                        p class="mt-1 text-xs uppercase tracking-[.2em] text-ash" { (label) }
                    }
                }
            }
        }
    }
}

fn section(id: &str, eyebrow: &str, title: &str, lead: &str, body: Markup) -> Markup {
    html! {
        section id=(id) class="py-24 even:bg-white/[.025]" {
            div class="mx-auto max-w-6xl px-6" {
                header class="mb-12 max-w-3xl" data-r="" {
                    p class="mb-3 flex items-center gap-3 text-xs font-semibold uppercase tracking-[.3em] text-amber" {
                        span class="h-px w-8 bg-amber" {} (eyebrow)
                    }
                    h2 class="text-3xl font-bold tracking-tight md:text-5xl" { (title) }
                    @if !lead.is_empty() { p class="mt-4 text-lg leading-relaxed text-ash" { (lead) } }
                }
                (body)
            }
        }
    }
}

/// A ruled list row: optional number, title, text. No boxes.
fn row(n: Option<usize>, title: &str, text: &str) -> Markup {
    html! {
        div class="grid gap-x-8 gap-y-1 border-t border-white/10 py-5 md:grid-cols-[3rem_15rem_1fr]" data-r="" {
            span class="text-sm font-bold text-amber" { @if let Some(n) = n { (format!("{:02}", n)) } }
            h3 class="font-semibold" { (title) }
            p class="leading-relaxed text-ash" { (text) }
        }
    }
}

fn group_title(t: &str) -> Markup {
    html! { h3 class="mb-2 mt-14 text-sm font-semibold uppercase tracking-[.25em] text-amber first:mt-0" data-r="" { (t) } }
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
    section("about", "About", "What is Exodus?",
        "A co-op PvE survival server for Arma Reforger, inspired by Arma 3 Exile. Squad up, earn money, and spend it on better gear and vehicles. Players cannot damage each other, so the threat is the infected and the AI.",
        html! {
            div class="grid gap-16 lg:grid-cols-[1.4fr_1fr]" {
                div {
                    h3 class="mb-8 text-sm font-semibold uppercase tracking-[.25em] text-ash" data-r="" { "A typical run" }
                    // Timeline: a single vertical line with markers.
                    ol class="relative ml-3 border-l border-white/15" {
                        @for (i, (t, x)) in steps.iter().enumerate() {
                            li class="relative pb-9 pl-8 last:pb-0" data-r="" {
                                span class="absolute -left-[7px] top-1.5 h-3 w-3 rounded-full bg-amber ring-4 ring-ink" {}
                                p class="text-xs font-bold tracking-widest text-amber" { (format!("STEP {:02}", i + 1)) }
                                h4 class="mt-1 text-xl font-semibold" { (t) }
                                p class="mt-1 max-w-xl leading-relaxed text-ash" { (x) }
                            }
                        }
                    }
                }
                div class="space-y-12" {
                    div data-r="" {
                        h3 class="mb-4 text-sm font-semibold uppercase tracking-[.25em] text-ash" { "Server staff" }
                        dl class="text-lg" {
                            div class="flex justify-between gap-4 border-t border-white/10 py-3" { dt class="text-ash" { "Owner / Creator" } dd class="font-semibold" { "wxndr" } }
                            div class="flex justify-between gap-4 border-y border-white/10 py-3" { dt class="text-ash" { "Administration" } dd class="font-semibold" { "LexiPaws" } }
                        }
                        p class="mt-3 text-sm text-ash" { "More staff will be added once staff applications open." }
                    }
                    div data-r="" {
                        h3 class="mb-3 text-sm font-semibold uppercase tracking-[.25em] text-amber" { "In beta" }
                        p class="leading-relaxed text-bone/90" {
                            "Expect bugs and ongoing fixes. Report issues on Discord with clear steps and video or screenshot evidence."
                        }
                    }
                }
            }
        })
}

fn features() -> Markup {
    let combat = [
        ("Mission sites", "Ten tiers of AI-held sites, from open scavenger camps and junkyard roadblocks up to walled depots, fortress strongholds and the Shadow Citadel. Higher tiers pay and drop more."),
        ("Event missions", "Six event types: contested airdrop, crash site, boss hunt, contaminated cache, moving convoy and armored strongpoint. Convoy vehicles cannot be claimed and are salvage only."),
        ("Keyed bunkers", "Guards, a boss, a siren and loot crates behind a vault door. Keys come in seven colors, and the Key Exchange trader swaps 5 keys of one color for 1 of the next."),
        ("Armed AI helicopters", "One or two AI gunships patrol the map and go after real threats. They avoid safezones. A takedown pays up to $75,000 into your bank."),
        ("Roaming AI and infected", "Bandit, higher-level and Citadel patrols roam the map, along with infected hordes. Toxic gas zones hurt anyone without a gas mask."),
    ];
    let economy = [
        ("Traders and economy", "The currency is in-game money only and cannot be bought. Sell prices are low on purpose, so missions are how you get ahead."),
        ("Garage and recovery", "Store vehicles in a persistent garage. Vehicles idle in a safezone are towed to it automatically. Die and your gear waits in a grave."),
        ("Base building", "Build with territory flags and code locks, using the Zimmerei building mod. Building is blocked in safezones, mission sites, military loot areas and towns."),
        ("Casino", "Blackjack, poker, roulette and slots in the safezone. The high-roller area unlocks for $500,000."),
    ];
    let progress = [
        ("Parties", "Private groups with invites, teammate map markers, and optional vehicle sharing that is off by default. Disconnecting holds your spot for 10 minutes."),
        ("XM8 tablet", "Open it with /xm8. Pages for objectives, party, vehicles, territory, key exchange rates, your profile and the rules."),
        ("Objectives", "66 one-time objectives, with up to two active at once. Rewards are paid into your bank."),
        ("Travel and home", "Use /safezone to teleport to a safezone (30 minute cooldown), or /home to your own territory flag (15 minutes). Both work on foot only."),
        ("Persistent progress", "Inventory, bank, objectives, position and vehicles are saved between sessions."),
    ];
    section("features", "Features", "What you'll find on the server",
        "Features and balance change often during beta. The Discord has the latest changes.",
        html! {
            (group_title("Combat and missions"))
            div class="border-b border-white/10" { @for (t, x) in combat { (row(None, t, x)) } }
            (group_title("Economy and base"))
            div class="border-b border-white/10" { @for (t, x) in economy { (row(None, t, x)) } }
            (group_title("Progress and squads"))
            div class="border-b border-white/10" { @for (t, x) in progress { (row(None, t, x)) } }
        })
}

fn vehicles() -> Markup {
    let groups = [
        ("Helicopters", "Ka-52, Mi-24, Mi-8, Mi-1, AH-64D, AH-1S, AH-6M / MH-6M, UH-1H and UH-13, plus the VT-22 tiltrotor. Prices run from $350,000 up to $20 million."),
        ("Jets", "The AV-8B Harrier VTOL, sold by the Black Market."),
        ("Armor", "BMD-1/2, BMP-1/2/3, CV9035, Chieftain, FV4034 and Warrior, all from the Black Market."),
        ("Light and wheeled", "Buggies, muscle cars, UAZ, M998 and M1025, JLTVs with turret options, BRDM-2, BTR-70, K17 APCs, Gladiator and SUVs, and trucks."),
    ];
    section("vehicles", "Vehicles", "What you can drive and fly",
        "Vehicles are bought from traders with in-game money and kept in your garage. They can be sold back to the garage for 50% of the current price.",
        html! {
            div class="grid items-center gap-12 lg:grid-cols-2" {
                div class="overflow-hidden" data-r="" {
                    img class="w-full" src="assets/community/hinds-over-sea.jpg" alt="Two Mi-24 helicopters over the coast" loading="lazy";
                }
                dl {
                    @for (name, text) in groups {
                        div class="border-t border-white/10 py-5 last:border-b" data-r="" {
                            dt class="mb-1 font-semibold text-amber" { (name) }
                            dd class="leading-relaxed text-bone/80" { (text) }
                        }
                    }
                }
            }
        })
}

fn gallery() -> Markup {
    let shots = [
        "hind-dusk", "ka52-ridge", "squad-tpose", "hinds-over-sea", "crash-site", "frog-lounge",
        "hinds-tarmac", "huey-patrol", "beetle-frogs", "hind-golden-hour", "osprey-pad", "snipers-smoke",
        "huey-sunset", "hind-dust", "night-patrol",
    ];
    section("gallery", "Gallery", "From the server",
        "Screenshots taken in-game by our players. Click one to see it full size.",
        html! {
            div class="columns-1 gap-3 sm:columns-2 lg:columns-3" {
                @for file in shots {
                    a class="group mb-3 block break-inside-avoid overflow-hidden" href=(format!("assets/community/{file}.jpg")) target="_blank" rel="noopener" {
                        img class="w-full transition-transform duration-500 group-hover:scale-[1.04]"
                            src=(format!("assets/community/{file}.jpg")) alt="Screenshot from the Exodus PvE server" loading="lazy";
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
        ("Open the browser", "Start Arma Reforger and open the Server Browser."),
        ("Search", "Search for \"Exodus PvE\" and pick a server."),
        ("Join", "Required mods download automatically the first time."),
    ];
    section("server", "Servers", "Join Exodus",
        "Two North America servers, both with BattlEye anti-cheat.",
        html! {
            div class="mb-16 border-b border-white/10" {
                @for (name, addr) in servers {
                    div class="flex flex-wrap items-center justify-between gap-4 border-t border-white/10 py-6" data-r="" {
                        h3 class="text-xl font-semibold md:text-2xl" { (name) }
                        div class="flex items-center gap-4" {
                            span class="font-mono text-lg text-amber" { (addr) }
                            button type="button" class="rounded-full border border-white/25 px-4 py-1.5 text-xs font-semibold text-white/80 transition-colors hover:border-amber hover:text-amber" data-copy=(addr) { "Copy" }
                        }
                    }
                }
            }
            (group_title("How to join"))
            div class="border-b border-white/10" {
                @for (i, (t, x)) in steps.iter().enumerate() { (row(Some(i + 1), t, x)) }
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
    section("rules", "Rules", "Server & Discord rules",
        "Read through every rule before hopping onto the server. All community members and survivors are expected to follow them.",
        html! {
            div class="border-b border-white/10" {
                @for (i, (t, x)) in rules.iter().enumerate() { (row(Some(i + 1), t, x)) }
            }
            p class="mt-8 text-bone/90" data-r="" {
                "Need help or found a bug? Open a support ticket or post in #bugs with clear steps and video or screenshot proof."
            }
        })
}

fn monetization() -> Markup {
    let outside = [
        "Supporter role and badge on Discord",
        "Supporter chat and voice lounge",
        "Behind-the-scenes development updates",
        "Name on the supporters list",
    ];
    let ingame = [
        "Priority queue / reserved slot (limited number)",
        "Custom name colour, tag or chat prefix",
        "Skins and retextures with identical stats and no camouflage advantage",
    ];
    section("monetization", "Support", "Supporting the server",
        "Nothing on this server can be bought to gain a gameplay advantage. Supporter perks are either outside the game or purely cosmetic, in line with the Bohemia Interactive Server Monetization Rules. Support helps cover hosting costs.",
        html! {
            div class="mb-14 flex flex-wrap items-baseline gap-x-6 gap-y-1" data-r="" {
                span class="text-6xl font-bold text-amber" { "$5.00" }
                span class="max-w-md text-ash" { "USD minimum. There is no fixed price: give what you like from there. Every supporter gets the same perks." }
            }
            div class="grid gap-12 md:grid-cols-2" {
                div data-r="" {
                    h3 class="mb-3 text-sm font-semibold uppercase tracking-[.25em] text-ash" { "Outside the game" }
                    ul class="border-b border-white/10" {
                        @for p in outside { li class="border-t border-white/10 py-3 text-bone/90" { (p) } }
                    }
                }
                div data-r="" {
                    h3 class="mb-3 text-sm font-semibold uppercase tracking-[.25em] text-ash" { "In game, cosmetic only" }
                    ul class="border-b border-white/10" {
                        @for p in ingame { li class="border-t border-white/10 py-3 text-bone/90" { (p) } }
                    }
                    p class="mt-3 text-xs uppercase tracking-widest text-amber" { "Draft · pending Bohemia approval" }
                }
            }
            div class="mt-12 flex flex-wrap items-center gap-4" data-r="" {
                a class="rounded-full bg-amber px-8 py-3 text-sm font-semibold text-ink transition-colors hover:bg-amber-hi" href=(KOFI_URL) target="_blank" rel="noopener" { "Support on Ko-fi" }
                span class="text-sm text-ash" { "Payments are processed by Ko-fi. Refund and cancellation policy to be announced." }
            }
        })
}

fn mods() -> Markup {
    section("mods", "Mods", "Third-party mods",
        "Every mod on a monetized server needs permission from its author, or a licence that allows monetized use. Author and permission details are being added.",
        html! {
            details class="border-y border-white/10" data-r="" {
                summary class="cursor-pointer py-5 font-semibold text-amber hover:text-amber-hi" { "Show full mod list (" (mods::MODS.len()) ")" }
                div class="max-h-[600px] overflow-auto pb-4" {
                    table class="w-full text-left text-sm" {
                        thead class="sticky top-0 bg-ink" { tr class="border-b border-white/10 text-ash" {
                            th class="py-3 pr-4 font-semibold" { "#" }
                            th class="py-3 pr-4 font-semibold" { "Mod" }
                            th class="py-3 pr-4 font-semibold" { "Version" }
                            th class="py-3 pr-4 font-semibold" { "Workshop" }
                            th class="py-3 pr-4 font-semibold" { "Author" }
                            th class="py-3 font-semibold" { "Permission" }
                        } }
                        tbody {
                            @for (i, (name, version, id)) in mods::MODS.iter().enumerate() {
                                tr class="border-b border-white/5" {
                                    td class="py-2 pr-4 text-ash" { (i + 1) }
                                    td class="py-2 pr-4" { (name) }
                                    td class="py-2 pr-4 text-ash" { (version) }
                                    td class="py-2 pr-4" {
                                        a class="text-amber hover:text-amber-hi" href={"https://reforger.armaplatform.com/workshop/" (id)} target="_blank" rel="noopener" { (id) }
                                    }
                                    td class="py-2 pr-4 text-ash" { "Pending" }
                                    td class="py-2 text-ash" { "Pending" }
                                }
                            }
                        }
                    }
                }
            }
        })
}

fn cta() -> Markup {
    html! {
        section class="relative overflow-hidden border-t border-white/10 py-24" {
            img class="pointer-events-none absolute inset-0 h-full w-full object-cover opacity-20" src="assets/community/hind-dusk.jpg" alt="" loading="lazy";
            div class="absolute inset-0 bg-gradient-to-t from-ink via-ink/70 to-ink" aria-hidden="true" {}
            div class="relative mx-auto max-w-3xl px-6 text-center" data-r="" {
                h2 class="text-3xl font-bold md:text-5xl" { "Ready to drop in?" }
                p class="mt-4 text-lg text-ash" { "Join the Discord for updates, support tickets, bug reports and to find a squad." }
                div class="mt-8 flex flex-wrap justify-center gap-4" {
                    a class="rounded-full bg-amber px-8 py-3 text-sm font-semibold text-ink transition-colors hover:bg-amber-hi" href=(DISCORD_URL) target="_blank" rel="noopener" { "Join the Discord" }
                    a class="rounded-full border border-white/30 px-8 py-3 text-sm font-semibold transition-colors hover:border-white" href="#server" { "Server addresses" }
                }
                p class="mt-6 text-sm text-ash" { "Bohemia and business enquiries: open a support ticket in the Discord." }
            }
        }
    }
}

fn footer() -> Markup {
    html! {
        footer class="border-t border-white/10 bg-black/40 py-10" {
            div class="mx-auto flex max-w-6xl flex-col gap-6 px-6 md:flex-row md:items-start md:justify-between" {
                div {
                    p class="font-display font-bold tracking-[.18em]" { "EXODUS" span class="text-amber" { " PVE" } }
                    p class="mt-3 max-w-xl text-xs leading-relaxed text-ash" {
                        (SITE) " is a community server and is not affiliated with or endorsed by Bohemia Interactive. "
                        "Arma Reforger is a trademark of Bohemia Interactive a.s."
                    }
                }
                nav class="flex flex-wrap gap-x-6 gap-y-2 text-sm text-ash" {
                    a class="hover:text-amber" href=(DISCORD_URL) target="_blank" rel="noopener" { "Discord" }
                    a class="hover:text-amber" href=(KOFI_URL) target="_blank" rel="noopener" { "Ko-fi" }
                    a class="hover:text-amber" href=(REPO_URL) target="_blank" rel="noopener" { "Source" }
                    a class="hover:text-amber" href="#top" { "Back to top" }
                }
            }
        }
    }
}
