use proc_macro::{Span, TokenStream};
use proc_macro2::Literal;
use quote::{format_ident, quote};
use syn::{LitInt, parse_macro_input};

pub fn create(input: TokenStream) -> TokenStream {
    let year = parse_macro_input!(input as LitInt);

    let Some(file) = Span::call_site().local_file() else {
        return syn::Error::new(year.span(), "Can not determine source file.")
            .to_compile_error()
            .into();
    };

    let parent = file.parent().unwrap();

    let mut days = std::fs::read_dir(parent)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| !name.contains("mod"))
        .filter(|name| name.starts_with("d"))
        .map(|name| {
            name.replace("d", "")
                .replace(".rs", "")
                .parse::<usize>()
                .unwrap()
        })
        .collect::<Vec<_>>();
    days.sort();

    let day_lits = days
        .iter()
        .map(|&d| Literal::u8_unsuffixed(d as u8))
        .collect::<Vec<_>>();

    let mods = days
        .iter()
        .map(|d| format_ident!("d{}", d))
        .collect::<Vec<_>>();

    quote! {
        #( mod #mods; )*

        pub(super) fn solve(
            day: u8,
            run_config: crate::RunConfig,
        ) -> Option<crate::PuzzleResult> {
            Some(match day {
                #(
                    #day_lits => super::solve_puzzle(
                        run_config,
                        input(day),
                        #mods::solve_a,
                        #mods::solve_b,
                    ),
                )*
                _ => return None,
            })
        }

        fn input<A: crate::PuzzleOutput, B: crate::PuzzleOutput>(day: u8) -> crate::Input<A, B> {
            crate::Input::<A, B>::load(day, #year)
        }
    }
    .into()
}
