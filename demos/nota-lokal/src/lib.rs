use wasm_bindgen::prelude::*;
use web_sys::{Element, HtmlInputElement, InputEvent};
use yew::prelude::*;

#[derive(Clone, PartialEq)]
struct LineItem {
    description: String,
    quantity: u64,
    unit_price_idr: u64,
}

#[derive(Debug, PartialEq)]
struct Totals {
    subtotal: u64,
    tax: u64,
    total: u64,
}

fn calculate_totals(items: &[LineItem], tax_percent: u64) -> Totals {
    let subtotal = items.iter().fold(0_u64, |sum, item| {
        sum.saturating_add(item.quantity.saturating_mul(item.unit_price_idr))
    });
    let tax = subtotal.saturating_mul(tax_percent.min(100)) / 100;

    Totals {
        subtotal,
        tax,
        total: subtotal.saturating_add(tax),
    }
}

fn format_idr(amount: u64) -> String {
    let mut digits: Vec<char> = amount.to_string().chars().rev().collect();
    let mut groups = Vec::new();

    while !digits.is_empty() {
        let group: String = digits.drain(..digits.len().min(3)).collect();
        groups.push(group.chars().rev().collect::<String>());
    }
    groups.reverse();

    format!("Rp {}", groups.join("."))
}

fn input_field(
    label: &'static str,
    input_type: &'static str,
    value: &str,
    placeholder: &'static str,
    oninput: Callback<InputEvent>,
) -> Html {
    html! {
        <label class="field">
            <span>{ label }</span>
            <input type={input_type} value={value.to_owned()} placeholder={placeholder} {oninput} />
        </label>
    }
}

#[function_component(App)]
fn app() -> Html {
    let business = use_state(|| "Nama usaha Anda".to_string());
    let customer = use_state(String::new);
    let invoice_number = use_state(|| "INV-001".to_string());
    let invoice_date = use_state(String::new);
    let payment_note = use_state(|| "Pembayaran sesuai kesepakatan.".to_string());
    let tax_percent = use_state(|| "0".to_string());
    let items = use_state(|| {
        vec![LineItem {
            description: "Jasa / produk".to_string(),
            quantity: 1,
            unit_price_idr: 100_000,
        }]
    });
    let on_business = {
        let business = business.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            business.set(input.value());
        })
    };
    let on_customer = {
        let customer = customer.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            customer.set(input.value());
        })
    };
    let on_invoice_number = {
        let invoice_number = invoice_number.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            invoice_number.set(input.value());
        })
    };
    let on_invoice_date = {
        let invoice_date = invoice_date.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            invoice_date.set(input.value());
        })
    };
    let on_payment_note = {
        let payment_note = payment_note.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            payment_note.set(input.value());
        })
    };
    let on_tax_percent = {
        let tax_percent = tax_percent.clone();
        Callback::from(move |event: InputEvent| {
            let input: HtmlInputElement = event.target_unchecked_into();
            let value = input.value().parse::<u64>().unwrap_or(0).min(100);
            tax_percent.set(value.to_string());
        })
    };
    let on_add_item = {
        let items = items.clone();
        Callback::from(move |_| {
            let mut next = (*items).clone();
            next.push(LineItem {
                description: String::new(),
                quantity: 1,
                unit_price_idr: 0,
            });
            items.set(next);
        })
    };
    let on_print = Callback::from(|_| {
        if let Some(window) = web_sys::window() {
            let _ = window.print();
        }
    });

    let parsed_tax = tax_percent.parse::<u64>().unwrap_or(0).min(100);
    let totals = calculate_totals(&items, parsed_tax);

    html! {
        <div class="app-shell">
            <header class="topbar screen-only">
                <a class="brand" href="#top">{ "nota lokal" }</a>
                <span>{ "Invoice sederhana, data tetap di perangkat Anda" }</span>
            </header>

            <main id="top">
                <section class="intro screen-only">
                    <p class="eyebrow">{ "GRATIS - TANPA LOGIN" }</p>
                    <h1>{ "Buat invoice yang siap dikirim." }</h1>
                    <p>{ "Isi detail transaksi, periksa preview, lalu cetak atau simpan sebagai PDF." }</p>
                </section>

                <div class="workspace">
                    <aside class="editor screen-only">
                        <h2>{ "Detail invoice" }</h2>
                        { input_field("Nama usaha", "text", &business, "Contoh: Studio Anda", on_business) }
                        { input_field("Nama pelanggan", "text", &customer, "Nama penerima invoice", on_customer) }

                        <div class="two-fields">
                            { input_field("Nomor invoice", "text", &invoice_number, "INV-001", on_invoice_number) }
                            { input_field("Tanggal", "date", &invoice_date, "", on_invoice_date) }
                        </div>

                        <div class="section-heading">
                            <h3>{ "Item" }</h3>
                            <button class="secondary-button" type="button" onclick={on_add_item}>{ "+ Tambah item" }</button>
                        </div>

                        <div class="items-editor">
                            { for items.iter().enumerate().map(|(index, item)| {
                                let on_description = {
                                    let items = items.clone();
                                    Callback::from(move |event: InputEvent| {
                                        let input: HtmlInputElement = event.target_unchecked_into();
                                        let mut next = (*items).clone();
                                        if let Some(item) = next.get_mut(index) {
                                            item.description = input.value();
                                        }
                                        items.set(next);
                                    })
                                };
                                let on_quantity = {
                                    let items = items.clone();
                                    Callback::from(move |event: InputEvent| {
                                        let input: HtmlInputElement = event.target_unchecked_into();
                                        let value = input.value().parse::<u64>().unwrap_or(1).max(1);
                                        let mut next = (*items).clone();
                                        if let Some(item) = next.get_mut(index) {
                                            item.quantity = value;
                                        }
                                        items.set(next);
                                    })
                                };
                                let on_unit_price = {
                                    let items = items.clone();
                                    Callback::from(move |event: InputEvent| {
                                        let input: HtmlInputElement = event.target_unchecked_into();
                                        let value = input.value().parse::<u64>().unwrap_or(0);
                                        let mut next = (*items).clone();
                                        if let Some(item) = next.get_mut(index) {
                                            item.unit_price_idr = value;
                                        }
                                        items.set(next);
                                    })
                                };
                                let on_remove = {
                                    let items = items.clone();
                                    Callback::from(move |_| {
                                        let mut next = (*items).clone();
                                        if index < next.len() {
                                            next.remove(index);
                                        }
                                        items.set(next);
                                    })
                                };
                                html! {
                                    <div class="item-editor" key={index.to_string()}>
                                        <label class="field">
                                            <span>{ "Deskripsi" }</span>
                                            <input type="text" value={item.description.clone()} placeholder="Nama jasa atau produk" oninput={on_description} />
                                        </label>
                                        <div class="item-numbers">
                                            <label class="field">
                                                <span>{ "Jumlah" }</span>
                                                <input type="number" min="1" value={item.quantity.to_string()} oninput={on_quantity} />
                                            </label>
                                            <label class="field">
                                                <span>{ "Harga satuan (IDR)" }</span>
                                                <input type="number" min="0" value={item.unit_price_idr.to_string()} oninput={on_unit_price} />
                                            </label>
                                            <button class="remove-button" type="button" aria-label="Hapus item" onclick={on_remove}>{ "Hapus" }</button>
                                        </div>
                                    </div>
                                }
                            }) }
                        </div>

                        { input_field("Pajak (%) - opsional", "number", &tax_percent, "0", on_tax_percent) }
                        <p class="field-hint">{ "Masukkan tarif sesuai kesepakatan/kebutuhan Anda. Aplikasi ini tidak menentukan kewajiban pajak." }</p>
                        { input_field("Catatan pembayaran", "text", &payment_note, "Instruksi pembayaran", on_payment_note) }

                        <button class="primary-button" type="button" onclick={on_print}>{ "Cetak / Simpan PDF" }</button>
                        <p class="privacy-note">{ "Data invoice hanya berada di halaman ini dan tidak dikirim ke server." }</p>
                    </aside>

                    <section class="preview-wrap" aria-label="Preview invoice">
                        <article class="paper">
                            <div class="invoice-heading">
                                <div>
                                    <p class="eyebrow">{ "DARI" }</p>
                                    <h2>{ (*business).clone() }</h2>
                                </div>
                                <div class="invoice-label">
                                    <p>{ "INVOICE" }</p>
                                    <strong>{ (*invoice_number).clone() }</strong>
                                </div>
                            </div>

                            <div class="recipient-grid">
                                <div>
                                    <p class="eyebrow">{ "TAGIHAN KEPADA" }</p>
                                    <strong>{ if customer.is_empty() { "Nama pelanggan" } else { &customer } }</strong>
                                </div>
                                <div>
                                    <p class="eyebrow">{ "TANGGAL" }</p>
                                    <strong>{ if invoice_date.is_empty() { "Belum diisi" } else { &invoice_date } }</strong>
                                </div>
                            </div>

                            <table class="invoice-table">
                                <thead>
                                    <tr>
                                        <th>{ "Deskripsi" }</th>
                                        <th>{ "Jumlah" }</th>
                                        <th>{ "Harga satuan" }</th>
                                        <th>{ "Total" }</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    { for items.iter().map(|item| html! {
                                        <tr>
                                            <td>{ if item.description.is_empty() { "Item" } else { &item.description } }</td>
                                            <td>{ item.quantity }</td>
                                            <td>{ format_idr(item.unit_price_idr) }</td>
                                            <td>{ format_idr(item.quantity.saturating_mul(item.unit_price_idr)) }</td>
                                        </tr>
                                    }) }
                                </tbody>
                            </table>

                            <div class="totals">
                                <div><span>{ "Subtotal" }</span><strong>{ format_idr(totals.subtotal) }</strong></div>
                                <div><span>{ format!("Pajak ({}%)", parsed_tax) }</span><strong>{ format_idr(totals.tax) }</strong></div>
                                <div class="grand-total"><span>{ "Total" }</span><strong>{ format_idr(totals.total) }</strong></div>
                            </div>

                            <footer class="invoice-footer">
                                <p class="eyebrow">{ "CATATAN" }</p>
                                <p>{ if payment_note.is_empty() { "Terima kasih atas kepercayaan Anda." } else { &payment_note } }</p>
                            </footer>
                        </article>
                    </section>
                </div>
            </main>
        </div>
    }
}

#[wasm_bindgen]
pub fn run_app() {
    let document = web_sys::window()
        .expect("no global window found")
        .document()
        .expect("no document found");

    let root: Element = document
        .get_element_by_id("app")
        .expect("element with id 'app' not found");

    yew::Renderer::<App>::with_root(root).render();
}

#[cfg(test)]
mod tests {
    use super::{calculate_totals, format_idr, LineItem};

    #[test]
    fn formats_indonesian_rupiah_with_group_separators() {
        assert_eq!(format_idr(0), "Rp 0");
        assert_eq!(format_idr(1_234_567), "Rp 1.234.567");
    }

    #[test]
    fn calculates_integer_subtotal_tax_and_total() {
        let items = [
            LineItem {
                description: "A".to_string(),
                quantity: 2,
                unit_price_idr: 125_000,
            },
            LineItem {
                description: "B".to_string(),
                quantity: 1,
                unit_price_idr: 50_000,
            },
        ];

        assert_eq!(
            calculate_totals(&items, 11),
            super::Totals {
                subtotal: 300_000,
                tax: 33_000,
                total: 333_000,
            }
        );
    }

    #[test]
    fn clamps_tax_and_saturates_large_amounts() {
        let items = [LineItem {
            description: "Large".to_string(),
            quantity: u64::MAX,
            unit_price_idr: 2,
        }];

        assert_eq!(
            calculate_totals(&items, 150),
            super::Totals {
                subtotal: u64::MAX,
                tax: u64::MAX / 100,
                total: u64::MAX,
            }
        );
    }
}
