//! Galla: Today (home) page.
//! `get_today` returns sample data and `add_line` only validates.
//! Replace the TODO parts with your SurrealDB queries.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Data the page needs
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineKind {
    Sale,
    Expense,
    TrustIn,
    TrustOut,
}

impl LineKind {
    pub fn is_in(self) -> bool {
        matches!(self, LineKind::Sale | LineKind::TrustIn)
    }
    fn needs_trustee(self) -> bool {
        matches!(self, LineKind::TrustIn | LineKind::TrustOut)
    }
    fn as_str(self) -> &'static str {
        match self {
            LineKind::Sale => "sale",
            LineKind::Expense => "expense",
            LineKind::TrustIn => "trust_in",
            LineKind::TrustOut => "trust_out",
        }
    }
    fn button_label(self) -> &'static str {
        match self {
            LineKind::Sale => "Sale",
            LineKind::Expense => "Expense",
            LineKind::TrustIn => "Got money",
            LineKind::TrustOut => "Gave money",
        }
    }
    fn sheet_title(self) -> &'static str {
        match self {
            LineKind::Sale => "Add sale",
            LineKind::Expense => "Add expense",
            LineKind::TrustIn => "Got money from",
            LineKind::TrustOut => "Gave money to",
        }
    }
    fn save_label(self) -> &'static str {
        match self {
            LineKind::Sale => "Save sale",
            LineKind::Expense => "Save expense",
            LineKind::TrustIn | LineKind::TrustOut => "Save entry",
        }
    }
    fn saved_label(self) -> &'static str {
        match self {
            LineKind::Sale => "Sale saved",
            LineKind::Expense => "Expense saved",
            LineKind::TrustIn | LineKind::TrustOut => "Entry saved",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub id: String,
    /// "14:32"
    pub time: String,
    pub kind: LineKind,
    /// "Sale", "Ali", "Electricity bill"...
    pub title: String,
    pub note: Option<String>,
    pub amount: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwedRow {
    pub id: String,
    pub name: String,
    pub phone: Option<String>,
    /// Positive: they owe you
    pub balance: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrusteeOption {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TodayData {
    /// "Tuesday, 1 December"
    pub date_label: String,
    pub opening: i64,
    pub should_have: i64,
    pub sales: i64,
    pub expenses: i64,
    pub trust_in: i64,
    pub trust_out: i64,
    /// Newest first
    pub lines: Vec<Line>,
    /// Top trustees who owe you, biggest first
    pub owed: Vec<OwedRow>,
    pub owed_total: i64,
    /// For the trustee picker
    pub trustees: Vec<TrusteeOption>,
}

// ---------------------------------------------------------------------------
// Server functions
// ---------------------------------------------------------------------------

#[server]
pub async fn get_today() -> Result<TodayData, ServerFnError> {
    // TODO: read today's `day` row, its sale/expense/entry lines,
    // and trustees with balance > 0 from SurrealDB.
    let lines = vec![
        Line {
            id: "l4".into(),
            time: "16:10".into(),
            kind: LineKind::TrustOut,
            title: "Ali".into(),
            note: Some("Back on Friday".into()),
            amount: 10_000,
        },
        Line {
            id: "l3".into(),
            time: "14:32".into(),
            kind: LineKind::Expense,
            title: "Expense".into(),
            note: Some("Electricity bill".into()),
            amount: 3_000,
        },
        Line {
            id: "l2".into(),
            time: "12:05".into(),
            kind: LineKind::TrustIn,
            title: "Bilal".into(),
            note: None,
            amount: 5_000,
        },
        Line {
            id: "l1".into(),
            time: "11:20".into(),
            kind: LineKind::Sale,
            title: "Sale".into(),
            note: Some("Morning".into()),
            amount: 8_500,
        },
    ];
    let owed = vec![
        OwedRow {
            id: "t1".into(),
            name: "Ali".into(),
            phone: Some("03001234567".into()),
            balance: 45_000,
        },
        OwedRow {
            id: "t2".into(),
            name: "Hamza".into(),
            phone: Some("03211234567".into()),
            balance: 22_000,
        },
        OwedRow {
            id: "t3".into(),
            name: "Usman".into(),
            phone: None,
            balance: 7_500,
        },
    ];
    Ok(TodayData {
        date_label: "Tuesday, 1 December".into(),
        opening: 100_000,
        should_have: 100_500,
        sales: 8_500,
        expenses: 3_000,
        trust_in: 5_000,
        trust_out: 10_000,
        lines,
        owed_total: owed.iter().map(|o| o.balance).sum(),
        owed,
        trustees: vec![
            TrusteeOption {
                id: "t1".into(),
                name: "Ali".into(),
            },
            TrusteeOption {
                id: "t4".into(),
                name: "Bilal".into(),
            },
            TrusteeOption {
                id: "t2".into(),
                name: "Hamza".into(),
            },
            TrusteeOption {
                id: "t3".into(),
                name: "Usman".into(),
            },
        ],
    })
}

#[server]
pub async fn add_line(
    kind: LineKind,
    amount: i64,
    note: String,
    trustee: Option<String>,
) -> Result<(), ServerFnError> {
    let note = note.trim().to_string();
    let trustee = trustee.filter(|t| !t.trim().is_empty());

    if amount <= 0 {
        return Err(ServerFnError::new("Enter an amount above 0."));
    }
    if kind.needs_trustee() && trustee.is_none() {
        return Err(ServerFnError::new("Choose who the money is with."));
    }
    if kind == LineKind::Expense && note.is_empty() {
        return Err(ServerFnError::new("Write what the expense was for."));
    }

    // TODO: one SurrealDB transaction:
    //   create the sale / expense / entry row,
    //   update day.live_total and day.totals,
    //   update trustee.balance for entries,
    //   write the audit row.
    Ok(())
}

// ---------------------------------------------------------------------------
// Page
// ---------------------------------------------------------------------------

#[component]
pub fn HomePage() -> impl IntoView {
    let add = ServerAction::<AddLine>::new();
    let today = Resource::new(move || add.version().get(), |_| get_today());
    let data = Signal::derive(move || today.get().and_then(Result::ok));

    let sheet = RwSignal::new(None::<LineKind>);
    let last_kind = RwSignal::new(LineKind::Sale);

    // Rows present on first load don't animate; rows added later do.
    let ready = RwSignal::new(false);
    Effect::new(move |_| {
        if data.get().is_some() {
            ready.set(true);
        }
    });

    // Close the sheet after a successful save.
    Effect::new(move |_| {
        if let Some(Ok(())) = add.value().get() {
            sheet.set(None);
        }
    });

    let open = move |kind: LineKind| {
        add.value().set(None);
        last_kind.set(kind);
        sheet.set(Some(kind));
    };

    view! {
        <main class="today">
            <header class="today__head">
                <h1 class="today__title">"Today"</h1>
                <p class="today__date">{move || data.get().map(|d| d.date_label)}</p>
            </header>

            <Transition fallback=|| view! { <p class="today__loading">"Opening today's page…"</p> }>
                {move || {
                    today
                        .get()
                        .and_then(|r| r.err())
                        .map(|e| view! { <p class="today__error" role="alert">{error_text(e)}</p> })
                }}

                <div class="today__grid">
                    <div class="today__main">
                        <Tally data/>

                        <div class="quick" role="group" aria-label="Add to today">
                            {[LineKind::Sale, LineKind::TrustIn, LineKind::Expense, LineKind::TrustOut]
                                .into_iter()
                                .map(|k| {
                                    let dir = if k.is_in() { "quick__btn is-in" } else { "quick__btn is-out" };
                                    view! {
                                        <button type="button" class=dir on:click=move |_| open(k)>
                                            <span class="quick__sign" aria-hidden="true">
                                                {if k.is_in() { "+" } else { "−" }}
                                            </span>
                                            <span class="quick__label">{k.button_label()}</span>
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>

                        <Totals data/>

                        <section class="ledger" aria-labelledby="ledger-title">
                            <h2 id="ledger-title" class="ledger__title">"Today's entries"</h2>
                            <Show when=move || data.get().map(|d| d.lines.is_empty()).unwrap_or(false)>
                                <p class="ledger__empty">
                                    "Nothing added yet. Use the buttons above to add the first sale or entry."
                                </p>
                            </Show>
                            <ol class="ledger__list">
                                <For
                                    each=move || data.get().map(|d| d.lines).unwrap_or_default()
                                    key=|l| l.id.clone()
                                    children=move |line| {
                                        let fresh = ready.get_untracked();
                                        view! { <LineRow line fresh/> }
                                    }
                                />
                            </ol>
                        </section>
                    </div>

                    <Owed data/>
                </div>
            </Transition>

            {move || {
                sheet.get().map(|kind| {
                    let trustees = data.get_untracked().map(|d| d.trustees).unwrap_or_default();
                    view! { <AddSheet kind trustees add sheet/> }
                })
            }}

            {move || {
                add.value()
                    .get()
                    .and_then(|r| r.ok())
                    .map(|_| {
                        view! {
                            <p class="alert--ok" role="status">
                                {last_kind.get_untracked().saved_label()}
                            </p>
                        }
                    })
            }}
        </main>
    }
}

// ---------------------------------------------------------------------------
// Pieces
// ---------------------------------------------------------------------------

/// The galla: what you should have right now.
#[component]
fn Tally(data: Signal<Option<TodayData>>) -> impl IntoView {
    view! {
        <section class="tally" aria-labelledby="tally-label">
            <div class="tally__body">
                <p id="tally-label" class="tally__label">"Should have"</p>
                // Re-created on every change, so the roll animation replays.
                {move || {
                    data.get().map(|d| {
                        view! {
                            <p class="tally__amount" aria-live="polite">
                                <span class="tally__rs">"Rs"</span>
                                <span class="tally__num">{fmt_num(d.should_have)}</span>
                            </p>
                        }
                    })
                }}
                {move || {
                    data.get().map(|d| {
                        let delta = d.should_have - d.opening;
                        let cls = if delta >= 0 { "tally__delta is-in" } else { "tally__delta is-out" };
                        let sign = if delta >= 0 { "+" } else { "−" };
                        view! {
                            <p class="tally__meta">
                                <span>"Started with Rs " {fmt_num(d.opening)}</span>
                                <span class=cls>{sign} {fmt_num(delta.abs())} " today"</span>
                            </p>
                        }
                    })
                }}
            </div>
            <a class="tally__close" href="/closing">"Close day"</a>
        </section>
    }
}

#[component]
fn Totals(data: Signal<Option<TodayData>>) -> impl IntoView {
    let item = move |label: &'static str, dir: &'static str, pick: fn(&TodayData) -> i64| {
        view! {
            <div class=format!("totals__item {dir}")>
                <dt>{label}</dt>
                <dd>{move || data.get().map(|d| fmt_num(pick(&d)))}</dd>
            </div>
        }
    };
    view! {
        <dl class="totals">
            {item("Sales", "is-in", |d| d.sales)}
            {item("Got from trustees", "is-in", |d| d.trust_in)}
            {item("Expenses", "is-out", |d| d.expenses)}
            {item("Gave to trustees", "is-out", |d| d.trust_out)}
        </dl>
    }
}

#[component]
fn LineRow(line: Line, fresh: bool) -> impl IntoView {
    let is_in = line.kind.is_in();
    let cls = format!(
        "ledger__row {} {}",
        if is_in { "is-in" } else { "is-out" },
        if fresh { "is-fresh" } else { "" }
    );
    view! {
        <li class=cls>
            <span class="ledger__time">{line.time}</span>
            <span class="ledger__what">
                <span class="ledger__name">{line.title}</span>
                {line.note.map(|n| view! { <span class="ledger__note">{n}</span> })}
            </span>
            <span class="ledger__amount">
                {if is_in { "+" } else { "−" }}
                {fmt_num(line.amount)}
            </span>
        </li>
    }
}

#[component]
fn Owed(data: Signal<Option<TodayData>>) -> impl IntoView {
    view! {
        <aside class="owed" aria-labelledby="owed-title">
            <h2 id="owed-title" class="owed__title">"Who has your money"</h2>
            <p class="owed__total">
                "Rs " {move || data.get().map(|d| fmt_num(d.owed_total))}
            </p>
            <Show
                when=move || data.get().map(|d| !d.owed.is_empty()).unwrap_or(false)
                fallback=|| view! { <p class="owed__empty">"Nobody owes you anything right now."</p> }
            >
                <ul class="owed__list">
                    {move || {
                        data.get()
                            .map(|d| d.owed)
                            .unwrap_or_default()
                            .into_iter()
                            .map(|o| {
                                let phone = o.phone.clone();
                                view! {
                                    <li class="owed__row">
                                        <a class="owed__name" href=format!("/trustees/{}", o.id)>{o.name}</a>
                                        <span class="owed__amount">{fmt_num(o.balance)}</span>
                                        {phone.map(|p| {
                                            view! {
                                                <span class="owed__actions">
                                                    <a class="owed__act" href=format!("tel:{p}")>"Call"</a>
                                                    <a class="owed__act" href=whatsapp_link(&p) target="_blank" rel="noopener">
                                                        "WhatsApp"
                                                    </a>
                                                </span>
                                            }
                                        })}
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ul>
            </Show>
            <a class="owed__all" href="/trustees">"See all trustees"</a>
        </aside>
    }
}

#[component]
fn AddSheet(
    kind: LineKind,
    trustees: Vec<TrusteeOption>,
    add: ServerAction<AddLine>,
    sheet: RwSignal<Option<LineKind>>,
) -> impl IntoView {
    let close = move || sheet.set(None);
    let dir = if kind.is_in() {
        "sheet__panel is-in"
    } else {
        "sheet__panel is-out"
    };
    let is_expense = kind == LineKind::Expense;

    view! {
        <div class="sheet" on:click=move |_| close()>
            <div
                class=dir
                role="dialog"
                aria-modal="true"
                aria-labelledby="sheet-title"
                on:click=|ev| ev.stop_propagation()
                on:keydown=move |ev| {
                    if ev.key() == "Escape" {
                        close();
                    }
                }
            >
                <h2 id="sheet-title" class="sheet__title">{kind.sheet_title()}</h2>

                <ActionForm action=add>
                    <div class="sheet__form">
                        <input type="hidden" name="kind" value=kind.as_str()/>

                        {kind.needs_trustee().then(|| {
                            view! {
                                <label class="field">
                                    <span class="field__label">"Trustee"</span>
                                    <select class="field__input" name="trustee" required=true>
                                        <option value="" disabled=true selected=true>"Choose a person"</option>
                                        {trustees
                                            .into_iter()
                                            .map(|t| view! { <option value=t.id>{t.name}</option> })
                                            .collect_view()}
                                    </select>
                                </label>
                            }
                        })}

                        <label class="field">
                            <span class="field__label">"Amount"</span>
                            <span class="field__money">
                                <span class="field__prefix">"Rs"</span>
                                <input
                                    class="field__input field__input--amount"
                                    name="amount"
                                    type="number"
                                    inputmode="numeric"
                                    min="1"
                                    step="1"
                                    required=true
                                    autofocus=true
                                />
                            </span>
                        </label>

                        <label class="field">
                            <span class="field__label">
                                {if is_expense { "What was it for?" } else { "Note (optional)" }}
                            </span>
                            <input
                                class="field__input"
                                name="note"
                                type="text"
                                autocomplete="off"
                                required=is_expense
                            />
                        </label>

                        {move || {
                            add.value()
                                .get()
                                .and_then(|r| r.err())
                                .map(|e| view! { <p class="sheet__error" role="alert">{error_text(e)}</p> })
                        }}

                        <div class="sheet__actions">
                            <button type="button" class="sheet__cancel" on:click=move |_| close()>
                                "Cancel"
                            </button>
                            <button
                                type="submit"
                                class="sheet__save"
                                aria-busy=move || add.pending().get().to_string()
                            >
                                {kind.save_label()}
                            </button>
                        </div>
                    </div>
                </ActionForm>
            </div>
        </div>
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// 125000 -> "1,25,000" (Pakistani lakh grouping)
pub fn fmt_num(amount: i64) -> String {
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

/// "0300 1234567" -> "https://wa.me/923001234567"
fn whatsapp_link(phone: &str) -> String {
    let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
    let intl = match digits.strip_prefix('0') {
        Some(rest) => format!("92{rest}"),
        None => digits,
    };
    format!("https://wa.me/{intl}")
}

fn error_text(e: ServerFnError) -> String {
    match e {
        ServerFnError::ServerError(msg) => msg,
        other => other.to_string(),
    }
}
