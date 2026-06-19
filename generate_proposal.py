from docx import Document
from docx.shared import Inches, Pt, Cm, RGBColor
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.enum.table import WD_TABLE_ALIGNMENT
from docx.oxml.ns import qn
from docx.oxml import OxmlElement
import datetime

doc = Document()

# ─── Styles ───
style = doc.styles['Normal']
font = style.font
font.name = 'Calibri'
font.size = Pt(11)

# Helper functions
def add_border_table(doc, rows, cols, margins_cm=0.3):
    table = doc.add_table(rows=rows, cols=cols)
    table.alignment = WD_TABLE_ALIGNMENT.CENTER
    for cell in table.columns[0].cells:
        cell.width = Cm(3)
    tbl = table._tbl
    tblPr = tbl.tblPr if tbl.tblPr is not None else OxmlElement('w:tblPr')
    borders = OxmlElement('w:tblBorders')
    for edge in ('top', 'left', 'bottom', 'right', 'insideH', 'insideV'):
        element = OxmlElement(f'w:{edge}')
        element.set(qn('w:val'), 'single')
        element.set(qn('w:sz'), '4')
        element.set(qn('w:space'), '0')
        element.set(qn('w:color'), '999999')
        borders.append(element)
    tblPr.append(borders)
    return table

def set_cell_shading(cell, color):
    shading = OxmlElement('w:shd')
    shading.set(qn('w:fill'), color)
    shading.set(qn('w:val'), 'clear')
    cell._tc.get_or_add_tcPr().append(shading)

def add_styled_heading(doc, text, level=1, color='1a5276'):
    h = doc.add_heading(text, level=level)
    for run in h.runs:
        run.font.color.rgb = RGBColor(*bytes.fromhex(color))
    return h

def add_para(doc, text, bold=False, italic=False, size=11, alignment=None, space_after=6):
    p = doc.add_paragraph()
    p.paragraph_format.space_after = Pt(space_after)
    if alignment:
        p.alignment = alignment
    run = p.add_run(text)
    run.bold = bold
    run.italic = italic
    run.font.size = Pt(size)
    run.font.name = 'Calibri'
    return p

def add_bullet(doc, text, bold_prefix=None):
    p = doc.add_paragraph(style='List Bullet')
    p.paragraph_format.space_after = Pt(2)
    if bold_prefix:
        run = p.add_run(bold_prefix)
        run.bold = True
        run.font.name = 'Calibri'
        run.font.size = Pt(11)
        run = p.add_run(text)
        run.font.name = 'Calibri'
        run.font.size = Pt(11)
    else:
        run = p.add_run(text)
        run.font.name = 'Calibri'
        run.font.size = Pt(11)
    return p

# ═══════════════════════════════════════════
# COVER PAGE
# ═══════════════════════════════════════════
for _ in range(6):
    doc.add_paragraph()

add_para(doc, 'PROPOSAL', bold=True, size=28, alignment=WD_ALIGN_PARAGRAPH.CENTER, space_after=6)
add_para(doc, 'PENAWARAN APLIKASI', bold=True, size=20, alignment=WD_ALIGN_PARAGRAPH.CENTER, space_after=6)

title_line = doc.add_paragraph()
title_line.alignment = WD_ALIGN_PARAGRAPH.CENTER
run = title_line.add_run('Sistem Manajemen Armada, Inventaris, &\nKeuangan Operasional')
run.bold = True
run.font.size = Pt(16)
run.font.color.rgb = RGBColor(26, 82, 118)
run.font.name = 'Calibri'

doc.add_paragraph()
doc.add_paragraph()

add_para(doc, '[Nama PT]', bold=True, size=14, alignment=WD_ALIGN_PARAGRAPH.CENTER, space_after=4)
add_para(doc, '[Alamat Perusahaan]', size=11, alignment=WD_ALIGN_PARAGRAPH.CENTER, space_after=4)
add_para(doc, '[Kontak / Email]', size=11, alignment=WD_ALIGN_PARAGRAPH.CENTER, space_after=4)

today = datetime.date.today().strftime('%d %B %Y')
add_para(doc, today, size=11, alignment=WD_ALIGN_PARAGRAPH.CENTER, space_after=4)

doc.add_page_break()

# ═══════════════════════════════════════════
# TABLE OF CONTENTS
# ═══════════════════════════════════════════
add_styled_heading(doc, 'DAFTAR ISI', level=1)
toc_items = [
    'Ringkasan Eksekutif',
    'Latar Belakang',
    'Tentang Aplikasi',
    'Fitur & Manfaat',
    '   A.  Otomatisasi yang Memudahkan',
    '   B.  Data Rapi & Terstruktur',
    '   C.  Laporan & Cetak Dokumen',
    'Perbandingan: Sebelum vs Sesudah',
    'Estimasi Biaya',
    'Penutup',
]
for item in toc_items:
    add_para(doc, item, size=11, space_after=2)

doc.add_page_break()

# ═══════════════════════════════════════════
# 1. RINGKASAN EKSEKUTIF
# ═══════════════════════════════════════════
add_styled_heading(doc, '1. Ringkasan Eksekutif', level=1)

add_para(doc, (
    'Dokumen ini mengajukan solusi digital berupa aplikasi manajemen terpadu yang dirancang '
    'khusus untuk membantu [Nama PT] dalam mengelola armada kendaraan, inventaris spare part, '
    'data karyawan, transaksi operasional, hingga laporan keuangan — semuanya dalam satu sistem '
    'offline yang aman dan mudah digunakan.'
))
add_para(doc, (
    'Aplikasi ini bekerja tanpa perlu internet, menyimpan data langsung di laptop perusahaan, '
    'dan melakukan backup secara otomatis setiap kali dijalankan. Dengan aplikasi ini, '
    'pekerjaan administratif yang biasanya memakan waktu berjam-jam bisa selesai dalam hitungan menit.'
))
add_para(doc, (
    'Proposal ini akan menjelaskan fitur-fitur utama aplikasi, manfaat yang akan dirasakan '
    'oleh perusahaan, serta estimasi biaya pengadaan dan implementasinya.'
))

doc.add_paragraph()

# ═══════════════════════════════════════════
# 2. LATAR BELAKANG
# ═══════════════════════════════════════════
add_styled_heading(doc, '2. Latar Belakang', level=1)

add_para(doc, (
    'Dalam menjalankan operasional perusahaan yang mengelola armada kendaraan, '
    'seringkali ditemui berbagai tantangan seperti:'
))

pain_points = [
    ('Data tercerai-berai ', '— catatan kendaraan, spare part, dan karyawan ada di buku, Excel, dan kertas yang berbeda-beda.'),
    ('Stok spare part tidak terpantau ', '— baru tahu kalau spare part habis saat sudah dibutuhkan, berujung pada keterlambatan servis.'),
    ('Masa berlaku STNK/KIR sering terlewat ', '— karena tidak ada pengingat otomatis, berakibat denda atau tilang.'),
    ('Kasbon dan uang jalan tidak terkontrol ', '— potongan kasbon sering lupa dicatat, saldo pinjaman karyawan tidak jelas.'),
    ('Laporan keuangan susah dibuat ', '— setiap mau bikin laporan harus rekap manual dari berbagai sumber.'),
    ('Tidak ada riwayat aktivitas ', '— kalau ada kesalahan data, sulit dilacak siapa yang mengubah dan kapan.'),
    ('Resiko kehilangan data ', '— file Excel bisa kehapus, laptop bisa rusak, catatan kertas bisa basah/robek.'),
]
for prefix, desc in pain_points:
    add_bullet(doc, desc, bold_prefix=prefix)

add_para(doc, (
    'Aplikasi yang kami tawarkan hadir untuk menyelesaikan semua masalah di atas '
    'dalam satu paket yang sederhana, offline, dan siap pakai.'
))

doc.add_paragraph()

# ═══════════════════════════════════════════
# 3. TENTANG APLIKASI
# ═══════════════════════════════════════════
add_styled_heading(doc, '3. Tentang Aplikasi', level=1)

add_para(doc, (
    'Aplikasi yang kami usulkan adalah sistem manajemen operasional berbasis desktop yang berjalan '
    'sepenuhnya offline di komputer/laptop perusahaan. Berikut karakteristik utamanya:'
))

about_items = [
    ('100% Offline ', '— Tidak perlu internet. Semua data tersimpan aman di laptop perusahaan sendiri.'),
    ('Backup Otomatis ', '— Setiap kali aplikasi dibuka, data langsung dicadangkan. Jika laptop rusak, backup masih tersedia.'),
    ('Mudah Digunakan ', '— Tampilan sederhana, tidak perlu pelatihan khusus. Cukup bisa pakai komputer dasar.'),
    ('Data Terpusat ', '— Semua data perusahaan dalam satu database. Tidak ada lagi file Excel berserakan.'),
    ('Multi-Pengguna ', '— Bisa dipakai oleh admin dan pemilik dengan hak akses yang berbeda.'),
]
for prefix, desc in about_items:
    add_bullet(doc, desc, bold_prefix=prefix)

doc.add_paragraph()

# ═══════════════════════════════════════════
# 4. FITUR & MANFAAT
# ═══════════════════════════════════════════
add_styled_heading(doc, '4. Fitur & Manfaat', level=1)

# ─── 4A. OTOMATISASI ───
add_styled_heading(doc, '4A. Otomatisasi yang Memudahkan', level=2)
add_para(doc, 'Fitur-fitur di bawah ini bekerja secara otomatis tanpa perlu campur tangan admin:', italic=True)

otomasi = [
    ('Backup Data Otomatis', 'Setiap kali aplikasi dijalankan, database langsung dicopy ke folder backup. Hanya 10 backup terbaru yang disimpan, yang lama otomatis dihapus. Data aman tanpa perlu mikir.'),
    ('Pengingat Masa Berlaku', 'Masa berlaku STNK, KIR, pajak, asuransi, dan jadwal servis tercatat di sistem. Kalau sudah mendekati jatuh tempo, aplikasi akan menampilkan peringatan dengan warna merah di halaman utama. Tidak akan ada lagi urusan administrasi yang terlewat.'),
    ('Potong Kasbon Otomatis', 'Ketika seorang karyawan memiliki pinjaman (kasbon) dan mengajukan uang jalan, potongan untuk membayar kasbon akan dihitung dan dicatat secara otomatis. Tidak perlu hitung manual, tidak ada yang terlewat. Jika potongan sudah melunasi kasbon, statusnya otomatis berubah menjadi "lunas".'),
    ('Catat Semua Aktivitas (Audit Trail)', 'Setiap kali ada yang menambah, mengubah, atau menghapus data — semua tercatat otomatis: siapa yang melakukannya, kapan, dan apa yang diubah. Kalau ada kesalahan, gampang dilacak.'),
    ('Deteksi Stok Menipis', 'Saat stok spare part sudah mencapai atau di bawah batas minimal yang ditentukan, aplikasi langsung memberi tahu. Admin bisa segera memesan sebelum stok habis.'),
    ('Laporan Keuangan Real-Time', 'Setiap transaksi yang dicatat langsung memperbarui laporan keuangan. Tidak perlu menunggu akhir bulan untuk rekap — data selalu siap setiap saat.'),
]
for title, desc in otomasi:
    p = doc.add_paragraph()
    p.paragraph_format.space_after = Pt(4)
    run = p.add_run(title + ': ')
    run.bold = True
    run.font.size = Pt(11)
    run.font.name = 'Calibri'
    run = p.add_run(desc)
    run.font.size = Pt(11)
    run.font.name = 'Calibri'

doc.add_paragraph()

# ─── 4B. DATA RAPI ───
add_styled_heading(doc, '4B. Data Rapi & Terstruktur', level=2)
add_para(doc, 'Semua data perusahaan tersimpan rapi dalam satu sistem dengan kategori yang jelas:', italic=True)

rapi = [
    ('Data Master (Kendaraan, Spare Part, Supplier, Klien, Karyawan)', 'Data kendaraan lengkap dengan plat nomor, brand, tahun, plus upload dokumen STNK dan KIR. Data spare part dengan stok dan satuan. Supplier, klien, dan karyawan — semua di satu tempat. Tidak ada lagi data tercecer.'),
    ('Alur Persetujuan (Approval)', 'Setiap pengajuan — baik itu kasbon, pembelian spare part, pengajuan biaya, surat izin jalan, atau uang jalan — harus mendapatkan persetujuan dari atasan terlebih dahulu. Ini mencegah pengeluaran yang tidak sah dan membuat semua keputusan tercatat.'),
    ('Invoice & Pembayaran', 'Buat tagihan untuk klien, catat pembayarannya (bisa dicicil), dan lihat statusnya: belum lunas, angsuran, atau lunas. Dilengkapi tanggal jatuh tempo dan bisa dicetak ke PDF.'),
    ('Surat Izin & Uang Jalan', 'Driver yang akan melakukan perjalanan dinas — izinnya tercatat, uang jalannya terdata, dan jika ada angsuran atau potongan kasbon, semuanya terkelola dengan rapi.'),
    ('Bukti Pengiriman (POD)', 'Setelah barang dikirim, foto bukti pengiriman bisa diupload dan terhubung ke invoice klien. Jika ada sengketa, bukti sudah siap.'),
    ('Riwayat Transaksi', 'Transaksi lama bisa diarsipkan agar tampilan tetap rapi, tapi tidak hilang. Kapan saja bisa dibuka kembali.'),
]
for title, desc in rapi:
    p = doc.add_paragraph()
    p.paragraph_format.space_after = Pt(4)
    run = p.add_run(title + ': ')
    run.bold = True
    run.font.size = Pt(11)
    run.font.name = 'Calibri'
    run = p.add_run(desc)
    run.font.size = Pt(11)
    run.font.name = 'Calibri'

doc.add_paragraph()

# ─── 4C. LAPORAN ───
add_styled_heading(doc, '4C. Laporan & Cetak Dokumen', level=2)
add_para(doc, 'Aplikasi ini menyediakan berbagai laporan yang bisa langsung dilihat atau diexport:', italic=True)

laporan = [
    'Laporan Biaya Kendaraan — rincian biaya per unit kendaraan, termasuk biaya perbaikan dan total pengeluaran.',
    'Laporan Stok Inventaris — total part, stok masuk/keluar, dan stok kritis.',
    'Laporan Supplier — statistik pembelian per supplier, total belanja, dan PO yang masih pending.',
    'Laporan Kinerja Mekanik — jumlah perbaikan dan total biaya per mekanik.',
    'Laporan Kasbon Karyawan — total pinjaman, yang sudah dibayar, dan yang masih outstanding.',
    'Laporan Keuangan — biaya inventaris, servis, kasbon, dan breakdown bulanan.',
    'Cetak Invoice (PDF) — tinggal masukkan nomor invoice, langsung jadi PDF siap kirim ke klien.',
    'Cetak Surat Izin Jalan (PDF) — surat izin siap cetak untuk driver.',
    'Export Excel — semua data bisa diexport ke Excel dengan satu klik.',
]
for item in laporan:
    add_bullet(doc, item)

doc.add_page_break()

# ═══════════════════════════════════════════
# 5. PERBANDINGAN
# ═══════════════════════════════════════════
add_styled_heading(doc, '5. Perbandingan: Sebelum vs Sesudah', level=1)

add_para(doc, 'Berikut perbandingan cara lama yang biasa dilakukan dibandingkan dengan menggunakan aplikasi ini:', space_after=8)

table = add_border_table(doc, 9, 3)

# Header row
headers = ['Aspek', 'Cara Lama (Manual)', 'Dengan Aplikasi Ini']
for i, header in enumerate(['Aspek', 'Cara Lama (Manual)', 'Dengan Aplikasi Ini']):
    cell = table.rows[0].cells[i]
    cell.text = ''
    p = cell.paragraphs[0]
    run = p.add_run(header)
    run.bold = True
    run.font.size = Pt(10)
    run.font.name = 'Calibri'
    run.font.color.rgb = RGBColor(255, 255, 255)
    set_cell_shading(cell, '1a5276')

perbandingan = [
    ('Data Kendaraan', 'Catatan buku/Excel terpisah', 'Semua di satu database, lengkap dengan dokumen'),
    ('Stok Spare Part', 'Cek gudang manual', 'Stok langsung terlihat, peringatan otomatis kalau mau habis'),
    ('STNK & KIR', 'Ingat-ingatan, sering telat', 'Pengingat otomatis, muncul di dashboard'),
    ('Kasbon Karyawan', 'Catatan manual, sering lupa potong', 'Potong otomatis dari uang jalan, status lunas real-time'),
    ('Laporan Keuangan', 'Rekap Excel setiap bulan', 'Laporan langsung jadi, real-time'),
    ('Pengajuan Biaya', 'via lisan/WhatsApp, tidak ada arsip', 'Semua via aplikasi, harus di-approve, ada riwayat'),
    ('Backup Data', 'Tidak pernah/sesekali copy manual', 'Backup otomatis setiap buka aplikasi'),
    ('Riwayat Perubahan', 'Tidak tercatat', 'Semua aktivitas tercatat otomatis siapa & kapan'),
]
for row_idx, (aspek, lama, baru) in enumerate(perbandingan, 1):
    table.rows[row_idx].cells[0].text = aspek
    table.rows[row_idx].cells[1].text = lama
    table.rows[row_idx].cells[2].text = baru
    for cell in table.rows[row_idx].cells:
        for paragraph in cell.paragraphs:
            for run in paragraph.runs:
                run.font.size = Pt(10)
                run.font.name = 'Calibri'
        set_cell_shading(cell, 'f2f4f4' if row_idx % 2 == 0 else 'ffffff')
    # bold the first column
    for run in table.rows[row_idx].cells[0].paragraphs[0].runs:
        run.bold = True

doc.add_paragraph()

# ═══════════════════════════════════════════
# 6. ESTIMASI BIAYA
# ═══════════════════════════════════════════
add_styled_heading(doc, '6. Estimasi Biaya', level=1)

add_para(doc, (
    'Berikut adalah estimasi biaya untuk pengadaan dan implementasi aplikasi. '
    'Harga bersifat fleksibel dan dapat disesuaikan dengan kebutuhan spesifik perusahaan.'
), space_after=8)

table2 = add_border_table(doc, 5, 2)

items2 = [
    ('Aplikasi JPP Manager (Lisensi 1 Perangkat)', '[Isi Harga]'),
    ('Instalasi & Konfigurasi Awal', '[Isi Harga]'),
    ('Pelatihan Penggunaan untuk Staff (2-3 sesi)', '[Isi Harga]'),
    ('Maintenance & Update 1 Tahun Pertama', '[Isi Harga]'),
]
# Header
cell = table2.rows[0].cells[0]
cell.text = ''
run = cell.paragraphs[0].add_run('Item')
run.bold = True; run.font.size = Pt(10); run.font.name = 'Calibri'
run.font.color.rgb = RGBColor(255, 255, 255)
set_cell_shading(cell, '1a5276')

cell = table2.rows[0].cells[1]
cell.text = ''
run = cell.paragraphs[0].add_run('Harga')
run.bold = True; run.font.size = Pt(10); run.font.name = 'Calibri'
run.font.color.rgb = RGBColor(255, 255, 255)
set_cell_shading(cell, '1a5276')

for idx, (item, price) in enumerate(items2, 1):
    table2.rows[idx].cells[0].text = item
    table2.rows[idx].cells[1].text = price
    for cell in table2.rows[idx].cells:
        for paragraph in cell.paragraphs:
            for run in paragraph.runs:
                run.font.size = Pt(10)
                run.font.name = 'Calibri'
        set_cell_shading(cell, 'f2f4f4' if idx % 2 == 0 else 'ffffff')

# Total row
row_total = table2.add_row()
row_total.cells[0].text = 'Total Investasi'
row_total.cells[1].text = '[Isi Total]'
for cell in row_total.cells:
    for paragraph in cell.paragraphs:
        for run in paragraph.runs:
            run.bold = True
            run.font.size = Pt(11)
            run.font.name = 'Calibri'
    set_cell_shading(cell, 'd4e6f1')

doc.add_paragraph()
add_para(doc, (
    '* Harga di atas adalah estimasi awal dan dapat berubah sesuai kesepakatan '
    'setelah diskusi lebih lanjut mengenai kebutuhan perusahaan. '
    'Maintenance tahun kedua dan seterusnya akan dikenakan biaya yang dinegosiasikan bersama.'
), italic=True, size=9)

doc.add_paragraph()

# ═══════════════════════════════════════════
# 7. PENUTUP
# ═══════════════════════════════════════════
add_styled_heading(doc, '7. Penutup', level=1)

add_para(doc, (
    'Demikian proposal penawaran aplikasi Sistem Manajemen Armada, Inventaris, '
    'dan Keuangan Operasional untuk [Nama PT]. Aplikasi ini dirancang untuk menggantikan '
    'sistem manual yang selama ini berjalan dengan solusi digital yang lebih rapi, '
    'efisien, dan terpercaya.'
))
add_para(doc, (
    'Kami sangat terbuka untuk melakukan demo langsung agar pihak perusahaan dapat '
    'melihat sendiri kemudahan dan manfaat dari aplikasi ini. Setelah demo, '
    'kami siap mendiskusikan lebih lanjut mengenai penyesuaian fitur, '
    'jadwal implementasi, dan detail biaya.'
))
add_para(doc, (
    'Terima kasih atas waktu dan perhatian yang diberikan. Kami berharap dapat bekerja sama '
    'dengan [Nama PT] untuk membantu operasional perusahaan menjadi lebih tertib dan efisien.'
))

doc.add_paragraph()
doc.add_paragraph()

add_para(doc, 'Hormat kami,', space_after=20)
add_para(doc, '[Nama / Tim Penjualan]', bold=True, space_after=4)
add_para(doc, '[Kontak Telepon / Email]', size=10, space_after=4)

# ─── SAVE ───
output_path = 'Proposal_JPP_Manager.docx'
doc.save(output_path)
print(f'Proposal berhasil dibuat: {output_path}')
