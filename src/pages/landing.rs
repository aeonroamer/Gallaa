//! Galla: public landing page.
//! Static content plus one small client-side demo in the hero.

use leptos::leptos_dom::helpers::set_interval_with_handle;
use leptos::prelude::*;
use std::time::Duration;

#[component]
pub fn LandingPage() -> impl IntoView {
    view! {
        <main class="land">
            <header class="land__top">
                <a class="land__brand" href="/">"Galla"</a>
                <a class="land__login" href="/login">"Log in"</a>
            </header>

            <Hero/>
            <HowADayGoes/>
            <TrusteesSection/>
            <ClosingSection/>
            <ReportsSection/>
            <LoginSection/>

            <footer class="land__foot">
                <span>"Galla by Aeon Logics"</span>
            </footer>
        </main>
    }
}

// ---------------------------------------------------------------------------
// Hero with the live drawer
// ---------------------------------------------------------------------------

/// (title, note, signed amount)
const DEMO: [(&str, &str, i64); 6] = [
    ("Sale", "Chargers and cables", 4_500),
    ("Ali", "Gave money", -10_000),
    ("Expense", "Usman's wage", -1_000),
    ("Bilal", "Got money back", 5_000),
    ("Sale", "Phone covers", 2_800),
    ("Expense", "Electricity bill", -3_000),
];
const DEMO_OPENING: i64 = 100_000;

#[component]
fn Hero() -> impl IntoView {
    // How many demo lines have been added so far (0..=DEMO.len())
    let step = RwSignal::new(0usize);

    // Effects only run in the browser, so the server render stays static.
    Effect::new(move |_| {
        let handle = set_interval_with_handle(
            move || step.update(|s| *s = (*s + 1) % (DEMO.len() + 1)),
            Duration::from_millis(2400),
        )
        .ok();
        on_cleanup(move || {
            if let Some(h) = handle {
                h.clear();
            }
        });
    });

    let total = move || DEMO_OPENING + DEMO[..step.get()].iter().map(|l| l.2).sum::<i64>();
    // Newest first, at most three
    let visible = move || (0..step.get()).rev().take(3).collect::<Vec<usize>>();

    view! {
        <section class="hero land__hero">
            <h1 class="land__title">"Your shop's whole hisaab, in one place."</h1>
            <p class="land__lead">
                "Galla keeps track of your sales, expenses and the money you give to and get from friends and partners. Every night it checks your cash, so you always know where you stand."
            </p>
            <div class="land__actions">
                <a class="land__cta" href="/login">"Log in"</a>
                <a class="land__link" href="#day">"See how a day works"</a>
            </div>

            <div class="drawer" aria-hidden="true">
                <p class="drawer__label">"Should have"</p>
                {move || {
                    let t = total();
                    view! {
                        <p class="drawer__amount">
                            <span class="drawer__rs">"Rs"</span>
                            <span>{fmt_num(t)}</span>
                        </p>
                    }
                }}
                <p class="drawer__from">"Started with Rs " {fmt_num(DEMO_OPENING)}</p>
                <ol class="drawer__lines">
                    <For
                        each=visible
                        key=|i| *i
                        children=move |i| {
                            let (title, note, amount) = DEMO[i];
                            let dir = if amount >= 0 { "drawer__line is-in" } else { "drawer__line is-out" };
                            view! {
                                <li class=dir>
                                    <span class="drawer__what">
                                        <span class="drawer__name">{title}</span>
                                        <span class="drawer__note">{note}</span>
                                    </span>
                                    <span class="drawer__money">
                                        {if amount >= 0 { "+" } else { "−" }}
                                        {fmt_num(amount.abs())}
                                    </span>
                                </li>
                            }
                        }
                    />
                </ol>
            </div>
        </section>
    }
}

// ---------------------------------------------------------------------------
// How a day goes (a real sequence, so it's numbered)
// ---------------------------------------------------------------------------

#[component]
fn HowADayGoes() -> impl IntoView {
    view! {
        <section id="day" class="land__section land__day">
            <h2 class="land__h2">"How a day goes"</h2>
            <ol class="daysteps">
                <li class="daystep">
                    <h3 class="daystep__title">"Morning"</h3>
                    <p>"Galla opens today's page with last night's closing cash. Nothing to type."</p>
                </li>
                <li class="daystep">
                    <h3 class="daystep__title">"During the day"</h3>
                    <p>
                        "Add sales, expenses and trustee money as it happens. The \"should have\" number keeps itself up to date. You never pick which bank it came from."
                    </p>
                </li>
                <li class="daystep">
                    <h3 class="daystep__title">"At night"</h3>
                    <p>"Type what each bank, wallet and drawer holds. Galla adds it up and shows the difference."</p>
                </li>
            </ol>
        </section>
    }
}

// ---------------------------------------------------------------------------
// Feature rows
// ---------------------------------------------------------------------------

#[component]
fn TrusteesSection() -> impl IntoView {
    let rows: [(&str, i64); 4] = [
        ("Ali", 45_000),
        ("Hamza", 22_000),
        ("Usman", 7_500),
        ("Kamran", -15_000),
    ];
    view! {
        <section class="land__section feature">
            <div class="feature__text">
                <h2 class="land__h2">"Know who has your money"</h2>
                <p>
                    "Every friend and partner you lend to or borrow from gets one running balance. No interest, just trust, written down."
                </p>
                <p>"When someone is taking too long, call or WhatsApp them straight from their page."</p>
            </div>
            <div class="well" aria-hidden="true">
                <ul class="mock-list">
                    {rows
                        .into_iter()
                        .map(|(name, bal)| {
                            let (cls, hint) = if bal >= 0 {
                                ("mock-list__amount is-in", "owes you")
                            } else {
                                ("mock-list__amount is-out", "you owe")
                            };
                            view! {
                                <li class="mock-list__row">
                                    <span class="mock-list__name">{name}</span>
                                    <span class="mock-list__hint">{hint}</span>
                                    <span class=cls>{fmt_num(bal.abs())}</span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </div>
        </section>
    }
}

#[component]
fn ClosingSection() -> impl IntoView {
    let wallets: [(&str, i64); 5] = [
        ("Cash drawer", 25_000),
        ("Meezan Bank", 5_000),
        ("HBL", 40_000),
        ("JazzCash", 30_000),
        ("Easypaisa", 13_800),
    ];
    let counted: i64 = wallets.iter().map(|w| w.1).sum();
    let should_have: i64 = 112_000;

    view! {
        <section class="land__section feature feature--flip">
            <div class="feature__text">
                <h2 class="land__h2">"Close the day in a minute"</h2>
                <p>
                    "Type what each account holds. Galla adds them up and compares the total with what you should have."
                </p>
                <p>
                    "What's left over is the day's JazzCash, Easypaisa and load profit. If something is missing, you'll see it straight away."
                </p>
            </div>
            <div class="well" aria-hidden="true">
                <ul class="mock-list">
                    {wallets
                        .into_iter()
                        .map(|(name, bal)| {
                            view! {
                                <li class="mock-list__row">
                                    <span class="mock-list__name">{name}</span>
                                    <span class="mock-list__amount">{fmt_num(bal)}</span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
                <dl class="mock-sum">
                    <div>
                        <dt>"Counted"</dt>
                        <dd>{fmt_num(counted)}</dd>
                    </div>
                    <div>
                        <dt>"Should have"</dt>
                        <dd>{fmt_num(should_have)}</dd>
                    </div>
                    <div class="mock-sum__result is-in">
                        <dt>"Fee profit"</dt>
                        <dd>"+" {fmt_num(counted - should_have)}</dd>
                    </div>
                </dl>
            </div>
        </section>
    }
}

#[component]
fn ReportsSection() -> impl IntoView {
    let rows: [(&str, i64, i64); 4] = [
        ("Today", 20_300, 1_800),
        ("This month", 4_12_000, 38_400),
        ("This year", 48_60_000, 4_51_000),
        ("Since you started", 1_12_40_000, 10_05_000),
    ];
    view! {
        <section class="land__section feature">
            <div class="feature__text">
                <h2 class="land__h2">"Reports without a calculator"</h2>
                <p>
                    "Sales, expenses, fee profit and trustee money for any day, the month so far, the year so far, or everything since you started."
                </p>
                <p>"Fix an old day and every total updates with it."</p>
            </div>
            <div class="well" aria-hidden="true">
                <table class="mock-table">
                    <thead>
                        <tr>
                            <th scope="col"></th>
                            <th scope="col">"Sales"</th>
                            <th scope="col">"Fee profit"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {rows
                            .into_iter()
                            .map(|(period, sales, fee)| {
                                view! {
                                    <tr>
                                        <th scope="row">{period}</th>
                                        <td>{fmt_num(sales)}</td>
                                        <td class="is-in">{fmt_num(fee)}</td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </div>
        </section>
    }
}

#[component]
fn LoginSection() -> impl IntoView {
    view! {
        <section class="land__section land__end">
            <h2 class="land__h2">"Any device, one login at a time"</h2>
            <p>
                "Use Galla on the shop computer or on your phone. Log in somewhere new and the old device is logged out, so two people can never change the hisaab at once."
            </p>
            <a class="land__cta" href="/login">"Log in"</a>
        </section>
    }
}

// ---------------------------------------------------------------------------

/// 125000 -> "1,25,000" (Pakistani lakh grouping)
fn fmt_num(amount: i64) -> String {
    let neg = amount < 0;
    let digits = amount.unsigned_abs().to_string();
    let out = if digits.len() <= 3 {
        digits
    } else {
        let (head, last3) = digits.split_at(digits.len() - 3);
        let mut groups: Vec<&str> = Vec::new();
        let mut rest = head;
        while rest.len() > 2 {
            let (a, b) = rest.split_at(rest.len() - 2);
            groups.push(b);
            rest = a;
        }
        if !rest.is_empty() {
            groups.push(rest);
        }
        groups.reverse();
        format!("{},{}", groups.join(","), last3)
    };
    if neg {
        format!("-{out}")
    } else {
        out
    }
}
