// IMPLEMENTASI GABUNGAN
// DARI SEMUA BAGIAN PROJEKNYA

use rand::Rng;
use std::io;

// IMPORT FILE DARI
// BILANGAN KOMPLEKS
mod Bilangan_Kompleks;

// PANGGIL FUNGSI YANG ADA
// DI BILANGAN KOMPLEKS
use Bilangan_Kompleks::BilanganKompleks;
use Bilangan_Kompleks::Print_Bilangan_Kompleks;

// IMPORT FILE
// DARI QUBIT
mod Qubit;
use Qubit::QubitStruct;
use Qubit::print_qubit;

// IMPORT FILE
// DARI GATE QUANTUM
mod Gate_Qubit;
use Gate_Qubit::MatrixGateQuantum;

// IMPORT FILE
// DARI PENGUKURAN QUBIT
mod Pengukuran;
use Pengukuran::MeasureQuantum;

fn main() {
    println!("MEMULAI PROGRAM QUANTUM!");
    // BAGIAN PENGGUNAAN
    // BILANGAN KOMPLEKS

    println!("MASUKKAN BILANGAN KOMPELKS HARUS");
    println!("TITIK KOMA SEPERTI 1.0, 3.0, -2.0,...");

    println!("MASUKKAN INPUT A REAL: ");
    let mut input_a_real = String::new();

    io::stdin()
        .read_line(&mut input_a_real)
        .expect("INPUT HARUS TERBACA!");

    let a_real: f64 = input_a_real.trim().parse().expect("HARUS TIPE DATA F64!");
    println!();

    println!("MASUKKAN INPUT B REAL: ");
    let mut input_b_real = String::new();

    io::stdin()
        .read_line(&mut input_b_real)
        .expect("INPUT HARUS TERBACA!");

    let b_real: f64 = input_b_real.trim().parse().expect("HARUS TIPE DATA F64");

    println!("MASUKKAN INPUT A IMAG: ");
    let mut input_a_imag = String::new();

    io::stdin()
        .read_line(&mut input_a_imag)
        .expect("INPUT HARUS TERBACA!");

    let a_imag: f64 = input_a_imag.trim().parse().expect("HARUS TIPE DATA F64");

    println!("MASUKKAN INPUT B IMAG: ");
    let mut input_b_imag = String::new();

    io::stdin()
        .read_line(&mut input_b_imag)
        .expect("INPUT HARUS TERBACA!");

    let b_imag: f64 = input_b_imag.trim().parse().expect("HARUS TIPE DATA F64");

    // IMPLEMENTASI OPERASI HITUNG
    // TERUTAMA PERTAMBAHAN, PENGURANGAN,
    // PERKALIAN, DAN PEMBAGIAN.

    // GABUNGKAN DAHULU KE DALAM SATU VARIABEL
    // TERUTAMA DENGAN PEMANGGILAN STRUCT BILANGAN KOMPLEKS.
    let a = BilanganKompleks {
        real: a_real,
        imag: a_imag,
    };

    let b = BilanganKompleks {
        real: b_real,
        imag: b_imag,
    };

    // MENAMPILKAN HASIL PADA
    // INPUT BILANGAN KOMPLEKS
    println!("INPUT DARI A BILANGAN KOMPLEKS: ");
    Print_Bilangan_Kompleks(a);

    println!("INPUT DARI B BILANGAN KOMPLEKS: ");
    Print_Bilangan_Kompleks(b);

    // MEMULAI OPERASI PERHITUNGAN
    // PADA BILANGAN KOMPLEKS
    let pertambahan = a + b;
    let pengurangan = a - b;
    let perkalian = a * b;
    let pembagian = a / b;

    println!("HASIL OUTPUT BILANGAN KOMPLEKS");

    print!("PERTAMBAHAN: ");
    Print_Bilangan_Kompleks(pertambahan);

    print!("PENGURANGAN: ");
    Print_Bilangan_Kompleks(pengurangan);

    print!("PERKALIAN: ");
    Print_Bilangan_Kompleks(perkalian);

    print!("PEMBAGIAN: ");
    Print_Bilangan_Kompleks(pembagian);

    println!("PENGUJIAN BILANGAN KOMPLEKS SUDAH BERAKHIR!");

    // MEMULAI PERHITUNGAN QUBIT
    // DI SINI HANYA TESTING SAJA
    println!("MEMULAI PERHITUNGAN QUBIT");

    // KITA MENGGUNAKAN INPUT DARI BILANGAN
    // KOMPLEKS TADI BIAR TIDAK MENAMBAHKAN PENGERJAAN
    // YANG BERLEBIHAN.
    let alpha_: BilanganKompleks = a;
    let beta_: BilanganKompleks = b;

    let penggabungan_alpha_beta = {
        QubitStruct {
            alpha: alpha_,
            beta: beta_,
        }
    };

    let perhitungan_qubit = QubitStruct::perhitungan_qubit(penggabungan_alpha_beta);

    println!("HASIL PERHITUNGAN QUBIT: ");
    print_qubit(perhitungan_qubit);

    println!("PERHITUNGAN QUBIT SELESAI!");

    // BAGIAN QUANTUM GATE
    // UNTUK IMPLEMENTASI DARI main.rs
    println!("MEMULAI SIMULASI QUANTUM GATE");

    // IMPLEMENTASI GATE
    // DARI PERHITUNGAN MATRIX
    let pauli_x_perhitungan: MatrixGateQuantum = MatrixGateQuantum::pauli_x();
    let pauli_y_perhitungan: MatrixGateQuantum = MatrixGateQuantum::pauli_y();
    let pauli_z_perhitungan: MatrixGateQuantum = MatrixGateQuantum::pauli_z();

    let hadarmand_perhitungan: MatrixGateQuantum = MatrixGateQuantum::hadarmad();
    let phase_perhitungan: MatrixGateQuantum = MatrixGateQuantum::phase();
    let pi_8_perhitungan: MatrixGateQuantum = MatrixGateQuantum::pi_8_gate();

    let pauli_x_result: QubitStruct = pauli_x_perhitungan.perhitungan_gate(penggabungan_alpha_beta);
    let pauli_y_result: QubitStruct = pauli_y_perhitungan.perhitungan_gate(penggabungan_alpha_beta);
    let pauli_z_result: QubitStruct = pauli_z_perhitungan.perhitungan_gate(penggabungan_alpha_beta);

    let hadarmard_result: QubitStruct =
        hadarmand_perhitungan.perhitungan_gate(penggabungan_alpha_beta);
    let phase_result: QubitStruct = phase_perhitungan.perhitungan_gate(penggabungan_alpha_beta);
    let pi_8_result: QubitStruct = pi_8_perhitungan.perhitungan_gate(penggabungan_alpha_beta);

    // MENAMPILKAN OUTPUT DARI
    // IMPLEMENTASI GATE MATRIX
    println!("HASIL PAULI X: ");
    print_qubit(pauli_x_result);

    println!("HASIL PAULI Y: ");
    print_qubit(pauli_y_result);

    println!("HASIL PAULI Z: ");
    print_qubit(pauli_z_result);

    println!("HASIL HADARMARD: ");
    print_qubit(hadarmard_result);

    println!("HASIL PHASE: ");
    print_qubit(phase_result);

    println!("HASIL PI/8: ");
    print_qubit(pi_8_result);

    println!("PERHITUNGAN GATE QUBIT SELESAI!");

    // IMPLEMENTASI PENGUKURAN QUBIT
    // PADA MAIN PROJEK INI.
    // INI ADALAH BAGIAN AKHIR DARI PROJEKNYA.

    println!("MEMULAI PERHITUNGAN PENGUKURAN QUBIT");

    let measure = MeasureQuantum {
        random_float_qubit: 0.0,
        hasil_perhitungan: 0,
    };

    let hasil_pengukuran_qubit = measure.perhitungan_measure_qubit(penggabungan_alpha_beta);

    println!("HASIL PERHITUNGAN PENGUKURAN QUBIT");
    print_qubit(hasil_pengukuran_qubit);

    println!("PROGRAM QUANTUM SELESAI!");
}
