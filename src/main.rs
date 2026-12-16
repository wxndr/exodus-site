use maud::{html, Markup, PreEscaped, DOCTYPE};
use std::{fs, io, path::Path};

const SITE: &str = "Exodus PvE";
const DISCORD_URL: &str = "https://discord.gg/8bEUf6ux5y";
const KOFI_URL: &str = "https://ko-fi.com/wxndr";
const REPO_URL: &str = "https://github.com/wxndr/exoduspve";
const BOHEMIA_RULES_URL: &str = "https://www.bohemia.net/monetization/armareforger";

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

  var btn=document.getElementById('menu-btn'), menu=document.getElementById('mobile-menu');
  if(btn&&menu){
    btn.addEventListener('click',function(){
      var open=menu.classList.toggle('hidden')===false;
      btn.setAttribute('aria-expanded',open);
      nav.classList.toggle('menu-open',open);
    });
    menu.querySelectorAll('a').forEach(function(a){a.addEventListener('click',function(){menu.classList.add('hidden');btn.setAttribute('aria-expanded',false);nav.classList.remove('menu-open');});});
  }

  document.querySelectorAll('[data-copy]').forEach(function(b){
    b.addEventListener('click',function(){
      navigator.clipboard.writeText(b.getAttribute('data-copy')).then(function(){
        var t=b.textContent; b.textContent='Copied'; setTimeout(function(){b.textContent=t;},1500);
      });
    });
  });

  var links=document.querySelectorAll('a[data-spy]');
  var map={}; links.forEach(function(l){ var k=l.getAttribute('data-spy'); (map[k]=map[k]||[]).push(l); });
  if('IntersectionObserver' in window){
    var spy=new IntersectionObserver(function(entries){
      entries.forEach(function(en){
        if(en.isIntersecting){
          links.forEach(function(l){l.classList.remove('active');});
          (map[en.target.id]||[]).forEach(function(l){l.classList.add('active');});
        }
      });
    },{rootMargin:'-45% 0px -50% 0px'});
    document.querySelectorAll('main section[id]').forEach(function(s){spy.observe(s);});
  }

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
                main {
                    (about())
                    (features())
                    (server())
                    (monetization())
                    (gallery())
                    (rules())
                }
                (footer())
                script { (PreEscaped(SCRIPT)) }
            }
        }
    }
}

const HERO_SHOTS: [&str; 6] = [
    "ka52-ridge", "snipers-smoke", "crash-site", "hind-dusk", "huey-sunset", "hinds-over-sea",
];

const NAV_LINKS: [(&str, &str); 6] = [
    ("about", "About"),
    ("features", "Features"),
    ("server", "Servers"),
    ("support", "Support"),
    ("gallery", "Gallery"),
    ("rules", "Rules"),
];

fn nav() -> Markup {
    html! {
        header class="nav fixed inset-x-0 top-0 z-50 transition-all duration-300" {
            div class="mx-auto flex max-w-6xl items-center justify-between gap-6 px-6 py-4" {
                a class="flex items-center gap-3" href="#top" aria-label="Exodus PvE home" {
                    span class="font-display text-lg font-bold tracking-[.18em] text-white" { "EXODUS" span class="text-amber" { " PVE" } }
                }
                nav class="hidden items-center gap-8 md:flex" aria-label="Main" {
                    @for (id, label) in NAV_LINKS {
                        a class="navlink" data-spy=(id) href=(format!("#{id}")) { (label) }
                    }
                }
                div class="flex items-center gap-3" {
                    a class="hidden rounded-full border border-amber/60 px-5 py-2 text-sm font-semibold text-amber transition-colors hover:bg-amber hover:text-ink sm:inline-block" href="#support" { "Support" }
                    a class="rounded-full bg-amber px-5 py-2 text-sm font-semibold text-ink transition-colors hover:bg-amber-hi" href=(DISCORD_URL) target="_blank" rel="noopener" { "Discord" }
                    button id="menu-btn" type="button" class="flex h-10 w-10 items-center justify-center rounded-full border border-white/20 text-white md:hidden" aria-label="Menu" aria-expanded="false" {
                        svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" { path d="M2 5h14M2 9h14M2 13h14" {} }
                    }
                }
            }
            div id="mobile-menu" class="hidden border-t border-white/10 bg-ink/95 backdrop-blur md:hidden" {
                nav class="mx-auto flex max-w-6xl flex-col px-6 py-3" aria-label="Mobile" {
                    @for (id, label) in NAV_LINKS {
                        a class="navlink border-b border-white/5 py-3 text-base" data-spy=(id) href=(format!("#{id}")) { (label) }
                    }
                }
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
        div class=(if n.is_some() { "grid gap-x-8 gap-y-1 border-t border-white/10 py-5 md:grid-cols-[3rem_15rem_1fr]" } else { "grid gap-x-8 gap-y-1 border-t border-white/10 py-5 md:grid-cols-[18rem_1fr]" }) data-r="" {
            @if let Some(n) = n { span class="text-sm font-bold text-amber" { (format!("{:02}", n)) } }
            h3 class="font-semibold" { (title) }
            p class="leading-relaxed text-ash" { (text) }
        }
    }
}

fn group_title(t: &str) -> Markup {
    html! { h3 class="mb-2 mt-12 text-sm font-semibold uppercase tracking-[.25em] text-amber first:mt-0" data-r="" { (t) } }
}

fn about() -> Markup {
    let steps = [
        ("Gear up", "Spawn at one of 16 deployment points and buy gear from the safezone traders. Bank your cash at ATMs."),
        ("Run missions", "Clear AI mission sites in ten difficulty tiers, plus events like crash sites, boss hunts, convoys and C-130 airdrops."),
        ("Crack bunkers", "Fight through guards and a boss, breach the vault with a matching key, and loot the crates."),
        ("Bring down gunships", "Armed AI helicopters patrol the map. A takedown pays up to $75,000."),
        ("Recover from death", "Your gear drops in a grave. Claim it, or collect it from the Gear Recovery Officer."),
    ];
    section("about", "About", "What is Exodus?",
        "A co-op PvE survival server for Arma Reforger, inspired by Arma 3 Exile. Squad up, earn money, and spend it on better gear and vehicles. Players cannot damage each other, so the threat is the infected and the AI.",
        html! {
            div class="grid gap-16 lg:grid-cols-[1.4fr_1fr]" {
                ol class="relative ml-3 border-l border-white/15" {
                    @for (i, (t, x)) in steps.iter().enumerate() {
                        li class="relative pb-8 pl-8 last:pb-0" data-r="" {
                            span class="absolute -left-[7px] top-1.5 h-3 w-3 rounded-full bg-amber ring-4 ring-ink" {}
                            h4 class="text-xl font-semibold" { span class="mr-3 text-sm font-bold text-amber" { (format!("{:02}", i + 1)) } (t) }
                            p class="mt-1 max-w-xl leading-relaxed text-ash" { (x) }
                        }
                    }
                }
                div data-r="" {
                    h3 class="mb-4 text-sm font-semibold uppercase tracking-[.25em] text-ash" { "Server staff" }
                    dl class="text-lg" {
                        div class="flex justify-between gap-4 border-t border-white/10 py-3" { dt class="text-ash" { "Owner / Creator" } dd class="font-semibold" { "wxndr" } }
                        div class="flex justify-between gap-4 border-y border-white/10 py-3" { dt class="text-ash" { "Administration" } dd class="font-semibold" { "LexiPaws" } }
                    }
                    p class="mt-3 text-sm text-ash" { "More staff will be added once staff applications open." }
                    p class="mt-8 text-sm leading-relaxed text-ash" {
                        span class="font-semibold text-amber" { "In beta. " }
                        "Expect bugs and ongoing fixes. Report issues on Discord with video or screenshot evidence."
                    }
                }
            }
        })
}

fn features() -> Markup {
    let items = [
        ("Missions and events", "Ten tiers of AI-held sites, plus six event types: contested airdrop, crash site, boss hunt, contaminated cache, moving convoy and armored strongpoint."),
        ("Keyed bunkers", "Guards, a boss and loot crates behind a vault door. Keys come in seven colors and can be exchanged 5-for-1 up the chain at the Key Exchange trader."),
        ("AI helicopters and infected", "One or two armed AI gunships patrol the map, along with bandit and Citadel patrols, infected hordes, and toxic gas zones."),
        ("Traders and economy", "Roughly 2,000 items, rated Common to Mythic, bought with in-game money earned from missions. Sell prices are low on purpose."),
        ("Vehicles and garage", "Helicopters like the Ka-52, Mi-24 and AH-64D, the VT-22 tiltrotor, the Harrier, armored vehicles and light wheeled vehicles, all kept in a persistent garage."),
        ("Base building", "Territory flags and code locks, using the Zimmerei building mod. Building is blocked in safezones, mission sites and towns."),
        ("Squads and tools", "Private parties, the XM8 tablet (/xm8), 66 one-time objectives, and /safezone and /home travel on cooldowns."),
        ("Extras", "A safezone casino with blackjack, poker, roulette and slots, and full persistence for inventory, bank and vehicles."),
    ];
    section("features", "Features", "What you'll find",
        "The main systems, kept short. The Discord has full details and the latest changes.",
        html! {
            div class="border-b border-white/10" { @for (t, x) in items { (row(None, t, x)) } }
        })
}

fn server() -> Markup {
    let servers = [
        ("Exodus PvE | Zimnitrita", "107.172.136.16:2001"),
        ("Exodus PvE | Everon", "107.172.136.16:2002"),
    ];
    section("server", "Servers", "Join Exodus",
        "Two North America servers with BattlEye. In Arma Reforger, open the Server Browser, search for \"Exodus PvE\" and join. Required mods download automatically the first time.",
        html! {
            div class="border-b border-white/10" {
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
        })
}

fn monetization() -> Markup {
    let now = [
        ("Discord supporter role", "A supporter badge and color on the Discord."),
        ("Supporters list", "Your name on the supporters list on this site and in the Discord."),
        ("Supporter text channel", "Access to a supporters-only text channel on the Discord."),
    ];
    let free_planned = [
        ("Vehicle paint presets", "A paint menu in the XM8 tablet and the /recolor command with 10 preset colors and a reset button. Free for every player, and only changes how your own vehicle looks."),
        ("Party clan tags", "Party leaders can set a clan tag and a tag color that shows in chat. Free for every player."),
    ];
    let vip = [
        ("VIP rank", "Any single donation of $5 USD or more grants VIP, a lifetime rank. Every VIP gets the same perks, whatever the amount. It is purely cosmetic and changes nothing about gear, stats, loot or progress."),
        ("VIP chat tag", "A neon green [VIP] tag in chat."),
        ("Advanced vehicle paint", "Fine RGB color adjustment for your vehicle, plus animated paint effects (rainbow, pulse, police and strobe), effect speed and a soft glow. Cosmetic only: vehicle stats, damage and handling are identical."),
    ];
    let planned = [
        ("Priority queue", "A limited number of priority queue or reserved slots."),
        ("Name color, tag and chat prefix", "A custom in-game name color, clan tag or personal chat prefix."),
        ("Cosmetics", "Reskins and retextures of existing items with identical stats, and small decorative items such as hats, armbands and glasses."),
        ("Community goals", "When a monthly donation goal is reached, everyone on the server gets a reward, such as extra loot spawns, an extra airdrop event, or a one-time cash claim. It is equal for every player, whether they donated or not."),
    ];
    let never = "In-game currency, discounts, weapons, ammo, clothing or gear with a gameplay use, vehicles, storage or garage slots, fast travel or other convenience features, base or building items, insurance, paid missions or events, ranks, and loot boxes.";
    section("support", "Support", "Support the server",
        "Exodus is free to play. Support helps cover hosting costs, and nothing on this server can be bought to gain a gameplay advantage.",
        html! {
            div class="mb-14 flex flex-wrap items-center gap-x-8 gap-y-4" data-r="" {
                a class="rounded-full bg-amber px-10 py-4 text-base font-semibold text-ink transition-colors hover:bg-amber-hi" href=(KOFI_URL) target="_blank" rel="noopener" { "Support on Ko-fi" }
                p class="max-w-md text-ash" { span class="font-bold text-amber" { "$5.00 USD minimum." } " Any donation of $5 USD or more grants VIP, and giving more doesn't unlock anything extra. Donate whenever you like, only if you want to help cover monthly upkeep and maintenance." }
            }
            (group_title("Available now, outside the game"))
            div class="border-b border-white/10" { @for (t, x) in now { (row(None, t, x)) } }
            (group_title("Pending Bohemia approval: VIP"))
            p class="mb-3 text-sm text-ash" data-r="" {
                "Pending approval from Bohemia Interactive. These are not live for supporters. They will only start once approved under its "
                a class="text-amber hover:text-amber-hi" href=(BOHEMIA_RULES_URL) target="_blank" rel="noopener" { "Arma Reforger server monetization rules" } "."
            }
            div class="border-b border-white/10" { @for (t, x) in vip { (row(None, t, x)) } }
            (group_title("Pending Bohemia approval: other proposals"))
            div class="border-b border-white/10" { @for (t, x) in planned { (row(None, t, x)) } }
            (group_title("In development, free for everyone"))
            p class="mb-3 text-sm text-ash" data-r="" { "These are not tied to any donation and every player gets them. They are not live yet." }
            div class="border-b border-white/10" { @for (t, x) in free_planned { (row(None, t, x)) } }
            (group_title("Never for sale"))
            p class="max-w-4xl leading-relaxed text-ash" data-r="" { (never) }

            details class="mt-14 border-y border-white/10" data-r="" {
                summary class="cursor-pointer py-5 font-semibold text-amber hover:text-amber-hi" { "Payment and refund policy" }
                div class="max-w-3xl space-y-4 pb-6 leading-relaxed text-ash" {
                    p { "Payments are made through Ko-fi, which uses PayPal or Stripe. Ko-fi is not the seller and does not hold or process the money. Your payment is between you and " (SITE) ", and we never see your card details." }
                    p { "Donations are voluntary gifts, given with nothing expected in return, and are not refundable. If you were charged twice or paid by mistake, open a support ticket on the Discord and we will review a refund." }
                    p { "Ko-fi's terms prohibit chargebacks and fraudulent disputes intended to harm the creator. If one is filed, supporter perks for that account will be removed." }
                    p { "If a perk is changed or removed, we will announce it on the Discord. Recurring support is managed by you through Ko-fi." }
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

fn rules() -> Markup {
    let groups: [(&str, &str, Vec<(&str, &str)>); 4] = [
        ("Community", "How we treat each other.", vec![
            ("Be Respectful", "Treat other survivors with respect. We've got a zero-tolerance policy for racism, hate speech, or being a jerk."),
            ("Join the Discord", "It's best to be in our Discord to stay up to date with rules, events, and announcements. It isn't a strict requirement, but it's highly recommended."),
            ("Fair Play", "Hackers are banned on sight. Don't use any software that gives you an unfair advantage."),
            ("Warnings & Bans", "Violations may result in warnings or bans. Serious or repeated abuse may lead to an immediate ban."),
        ]),
        ("Gameplay", "PvE only. Work together.", vec![
            ("PvE Focus", "Exodus is all about surviving the world together. Work with other players to take down the infected and AI whenever you can. There's zero reason to cause drama or problems that make others' experience worse."),
            ("No PvP", "Player vs. Player (PvP) and Killing on Sight (KOS) are strictly not active on the server."),
            ("Respect the Loot", "Don't steal from other players, raid their bases, or take their cars. We're all fighting the same zombies and bandits."),
            ("First Come, First Served", "The first player at a mission, loot site or encounter has priority. Do not interfere or take their rewards without permission. If it's occupied, move on. Ignoring this rule can result in a warning or ban."),
        ]),
        ("Safezone and vehicles", "Keep hubs usable for everyone.", vec![
            ("Respect the Safezone", "Keep traders, roads and entrances clear. No vehicle theft, harassment or disruptive behavior."),
            ("Vehicles & Helis", "Store your vehicles in your garage. Vehicles left idle in a safezone are towed to your garage after 45 minutes, and vehicles idle anywhere else are garaged after 48 hours."),
        ]),
        ("Help and bugs", "Evidence makes everything faster.", vec![
            ("Getting Help", "We only compensate for game-breaking bugs if you have video or screenshot evidence. Videos are the most reliable, so record your sessions to avoid undocumented losses."),
            ("Bug Reports Earn Rewards", "Report bugs in Discord with clear steps and evidence. Verified reports can earn in-game rewards. Do not exploit bugs while waiting for a fix."),
        ]),
    ];
    let mut n = 0usize;
    let numbered: Vec<(&str, &str, Vec<(usize, &str, &str)>)> = groups
        .iter()
        .map(|(name, blurb, items)| {
            let v = items
                .iter()
                .map(|(t, x)| {
                    n += 1;
                    (n, *t, *x)
                })
                .collect();
            (*name, *blurb, v)
        })
        .collect();
    section("rules", "Rules", "Server & Discord rules",
        "The short version: be decent, keep it PvE, first come first served, and keep evidence of bugs. The full rules are below, and everyone is expected to follow them.",
        html! {
            @for (name, blurb, items) in &numbered {
                div class="mb-12 last:mb-0" {
                    div class="mb-3 flex flex-wrap items-baseline gap-x-4" data-r="" {
                        h3 class="text-sm font-semibold uppercase tracking-[.25em] text-amber" { (name) }
                        span class="text-sm text-ash" { (blurb) }
                    }
                    div class="border-b border-white/10" {
                        @for (num, t, x) in items { (row(Some(*num), t, x)) }
                    }
                }
            }
            p class="mt-10 text-bone/90" data-r="" {
                "Need help or found a bug? Open a support ticket or post in #bugs on the Discord with clear steps and video or screenshot proof."
            }
        })
}

fn footer() -> Markup {
    html! {
        footer class="border-t border-white/10 bg-black/50" {
            div class="mx-auto grid max-w-6xl gap-12 px-6 py-14 md:grid-cols-[1.6fr_1fr_1fr_1fr]" {
                div {
                    div class="flex items-center gap-3" {
                        span class="font-display text-lg font-bold tracking-[.18em]" { "EXODUS" span class="text-amber" { " PVE" } }
                    }
                    p class="mt-4 max-w-sm text-sm leading-relaxed text-ash" {
                        "An Arma 3 Exile-inspired co-op PvE survival server for Arma Reforger. In beta."
                    }
                    a class="mt-6 inline-block rounded-full bg-amber px-6 py-2.5 text-sm font-semibold text-ink transition-colors hover:bg-amber-hi" href=(DISCORD_URL) target="_blank" rel="noopener" { "Join the Discord" }
                }
                div {
                    h4 class="mb-4 text-xs font-semibold uppercase tracking-[.25em] text-white/60" { "Explore" }
                    ul class="space-y-2 text-sm text-ash" {
                        @for (id, label) in NAV_LINKS { li { a class="transition-colors hover:text-amber" href=(format!("#{id}")) { (label) } } }
                    }
                }
                div {
                    h4 class="mb-4 text-xs font-semibold uppercase tracking-[.25em] text-white/60" { "Community" }
                    ul class="space-y-2 text-sm text-ash" {
                        li { a class="transition-colors hover:text-amber" href=(DISCORD_URL) target="_blank" rel="noopener" { "Discord" } }
                        li { a class="transition-colors hover:text-amber" href=(KOFI_URL) target="_blank" rel="noopener" { "Ko-fi" } }
                        li { a class="transition-colors hover:text-amber" href=(REPO_URL) target="_blank" rel="noopener" { "Source code" } }
                    }
                }
                div {
                    h4 class="mb-4 text-xs font-semibold uppercase tracking-[.25em] text-white/60" { "Info" }
                    ul class="space-y-2 text-sm text-ash" {
                        li { a class="transition-colors hover:text-amber" href="#support" { "Payment and refund policy" } }
                        li { a class="transition-colors hover:text-amber" href=(BOHEMIA_RULES_URL) target="_blank" rel="noopener" { "Bohemia monetization rules" } }
                        li { a class="transition-colors hover:text-amber" href="#top" { "Back to top" } }
                    }
                }
            }
            div class="border-t border-white/10" {
                div class="mx-auto flex max-w-6xl flex-col gap-2 px-6 py-6 text-xs leading-relaxed text-ash/80 md:flex-row md:items-center md:justify-between" {
                    p { "© 2026 " (SITE) ". Community server, not affiliated with or endorsed by Bohemia Interactive." }
                    p { "Arma Reforger is a trademark of Bohemia Interactive a.s." }
                }
            }
        }
    }
}
