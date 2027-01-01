// Synthetic agent contexts. Keep tool results deterministic across revisions.
use std::fmt::Write;

pub fn coding() -> String {
    let mut text = String::from(
        r#"User: Fix the intermittent pagination failure in the export worker. Preserve ordering.
Assistant: I'll compare the cursor query with the rows emitted by the integration test.
Tool: rg -n 'cursor|ORDER BY' src/export
src/export/page.rs:74: let cursor = page.last().map(|row| row.created_at);
src/export/query.sql:5: ORDER BY created_at, id LIMIT $2
Tool: cargo test --test export -- --nocapture
running 1 test
test export_with_concurrent_writes ... FAILED
thread 'export_with_concurrent_writes' panicked at tests/export.rs:107:5:
assertion failed: page.windows(2).all(|w| w[0].id != w[1].id)
Assistant: The cursor needs both parts of the sort key.
Tool: git diff
diff --git a/src/export/query.sql b/src/export/query.sql
@@ -3,3 +3,3 @@
-WHERE created_at >= $1
-ORDER BY created_at, id LIMIT $2
+WHERE (created_at, id) > ($1, $2)
+ORDER BY created_at, id LIMIT $3
Tool: cargo test --test export -- --nocapture
"#,
    );
    for page in 0..512 {
        let start = page * 64;
        writeln!(text, "DEBUG export::page{{page={page}}} src/export/page.rs:81 cursor=({},{start}) rows=64 ids={}..={} elapsed_us={}",
            start / 96, start + 1, start + 64, 250 + page * 37 % 180).unwrap();
    }
    text.push_str(
        "test export_with_concurrent_writes ... ok\nUser: Which edge cases still need tests?",
    );
    text
}

pub fn i18n() -> String {
    let mut text = String::from(
        "User: Review the localization queue for missing placeholders, plural forms and bidirectional text. Preserve the original Unicode.\nTool: translation_memory.search\n",
    );
    let entries = [
        (
            "ja-JP",
            "注文 #{id} の配送先を変更できますか？",
            "発送前であれば、注文履歴から変更できます。",
        ),
        (
            "ar-EG",
            "لم يصلني تأكيد الحجز رقم {id} بعد.",
            "يرجى التحقق من مجلد الرسائل غير المرغوب فيها.",
        ),
        (
            "hi-IN",
            "ऑर्डर {id} की रसीद कहाँ मिलेगी?",
            "खरीदारी का विवरण खोलें और रसीद डाउनलोड करें।",
        ),
        (
            "fr-FR",
            "L’envoi {id} est arrivé au cafe\u{301} ☕️",
            "Le colis est disponible jusqu’au 1ᵉʳ août.",
        ),
        (
            "zh-CN",
            "如何退回订单 {id} 中的一件商品？",
            "请在订单详情中选择“申请退货”。",
        ),
        (
            "ko-KR",
            "예약 번호 {id}의 날짜를 바꿀 수 있나요?",
            "예약 내역에서 변경 가능한 날짜를 확인하세요.",
        ),
        (
            "es-MX",
            "¿Puedo pagar el pedido {id} en dos partes?",
            "Puedes elegir pagos a plazos al finalizar la compra.",
        ),
        (
            "th-TH",
            "ตรวจสอบสถานะคำสั่งซื้อ {id} ได้ที่ไหน",
            "ดูสถานะได้ในหน้าประวัติการสั่งซื้อ",
        ),
    ];
    for (id, (locale, question, answer)) in entries.iter().cycle().take(384).enumerate() {
        writeln!(
            text,
            r#"{{"ticket":{id},"locale":"{locale}","question":"{question}","reply":"{answer}"}}"#
        )
        .unwrap();
    }
    text.push_str(
        "Assistant: Which translations should a native speaker review before publication?",
    );
    text
}

pub fn office() -> String {
    let mut text = String::from(
        r#"User: Draft the monthly budget update for the operations team. Reconcile the attachment with the meeting notes and flag any invoices awaiting approval.
Tool: mail.search
From: finance@example.org
Subject: Re: July close / regional spending
Please use the revised forecast from Tuesday. Facilities moved the relocation into August. We still need receipts for the training sessions in Dublin.
> Do we include the renewal in this quarter?
> Yes, procurement signed on Friday but the invoice is still pending.
Tool: calendar.get_notes
## Operations review
- Morgan to confirm the outstanding purchase orders by Thursday.
- Keep travel and training separate in the variance table.
- Exclude pending items from paid totals and show them in a separate column.
Tool: spreadsheet.read("July close", "Invoices!A1:G1025")
Invoice,Date,Region,Category,Forecast USD,Actual USD,Status
"#,
    );
    for row in 0..1024 {
        let region = ["Dublin", "Toronto", "Singapore"][row % 3];
        let category = ["Facilities", "Travel", "Training", "Software"][row % 4];
        let status = if row % 7 == 0 { "Pending" } else { "Paid" };
        let budget = 200 + (row * 197) % 4800;
        writeln!(
            text,
            "INV-{:05},2026-07-{:02},{region},{category},{budget}.00,{}.{:02},{status}",
            8200 + row,
            1 + row % 31,
            budget + row % 113 - 50,
            row * 17 % 100
        )
        .unwrap();
    }
    text.push_str(
        "User: Include a three-sentence executive summary and a table of the top five variances.",
    );
    text
}
