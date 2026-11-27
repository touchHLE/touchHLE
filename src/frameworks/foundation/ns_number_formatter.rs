/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `NSNumberFormatter`.

use crate::{
    environment::Environment,
    frameworks::foundation::{ns_string, ns_value::NSNumberHostObject, NSUInteger},
    objc::{id, objc_classes, ClassExports, HostObject, NSZonePtr},
};

// TODO: add other formatter behaviors
pub type NSNumberFormatterBehavior = NSUInteger;
pub const NSNumberFormatterBehaviorDefault: NSNumberFormatterBehavior = 0;
pub const NSNumberFormatterBehavior10_4: NSNumberFormatterBehavior = 1040;

// TODO: add other number styles
pub type NSNumberFormatterStyle = NSUInteger;
pub const NSNumberFormatterNoStyle: NSNumberFormatterStyle = 0;
pub const NSNumberFormatterDecimalStyle: NSNumberFormatterStyle = 1;

struct NSNumberFormatterHostObject {
    formatter_behavior: NSNumberFormatterBehavior,
    number_style: NSNumberFormatterStyle,
    currency_grouping_separator: Option<id>, // NSString *
}
impl HostObject for NSNumberFormatterHostObject {}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation NSNumberFormatter: NSFormatter

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::new(NSNumberFormatterHostObject {
        formatter_behavior: NSNumberFormatterBehaviorDefault,
        number_style: NSNumberFormatterNoStyle,
        currency_grouping_separator: None, // NSString *
    });
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

- (())setFormatterBehavior:(NSNumberFormatterBehavior)formatter_behavior {
    assert!(formatter_behavior == NSNumberFormatterBehaviorDefault || formatter_behavior == NSNumberFormatterBehavior10_4);
    env.objc.borrow_mut::<NSNumberFormatterHostObject>(this).formatter_behavior = formatter_behavior;
}

- (())setNumberStyle:(NSNumberFormatterStyle)number_style {
    assert!(number_style == NSNumberFormatterNoStyle || number_style == NSNumberFormatterDecimalStyle);
    env.objc.borrow_mut::<NSNumberFormatterHostObject>(this).number_style = number_style;
}

- (())setCurrencyGroupingSeparator:(id)separator { // NSString *
    env.objc.borrow_mut::<NSNumberFormatterHostObject>(this).currency_grouping_separator = Some(separator);
}

- (id)stringFromNumber:(id)number { // NSNumber *
    let number_style = env.objc.borrow::<NSNumberFormatterHostObject>(this).number_style;
    let raw_number = env.objc.borrow::<NSNumberHostObject>(number).as_double();
    let currency_grouping_separator = get_overriden_separator(env, this);

    // TODO: Add other formats depending on locale
    // Default to the international format for now
    let international_leading_digits = 3;
    let mut final_string = format_number_with_separator(
        raw_number,
        currency_grouping_separator.chars().nth(0).unwrap(),
        international_leading_digits
    );

    return match number_style {
        NSNumberFormatterNoStyle => ns_string::from_rust_string(env, final_string),
        NSNumberFormatterDecimalStyle => {
            append_decimal_if_exists(
                &mut final_string,
                raw_number,
                &currency_grouping_separator
            );
            ns_string::from_rust_string(env, final_string)
        },
        _ => unimplemented!(),
    }
}

// TODO

@end

};

/// Formats numbers with a given separator and amount of leading digits
fn format_number_with_separator(
    number: f64,
    separator: char,
    leading_digits_format: usize,
) -> String {
    let mut byte_string = number.to_string().into_bytes();
    let separator_byte = separator as u8;

    let mut index = byte_string.len();
    while index > leading_digits_format {
        index -= leading_digits_format;
        byte_string.insert(index, separator_byte);
    }

    String::from_utf8(byte_string).unwrap()
}

/// Appends a decimal to a string given a number,
/// if that number has decimal values
fn append_decimal_if_exists(string: &mut String, number: f64, decimal: &str) {
    let decimals = number % 1.0;
    if decimals != 0.0 {
        string.push_str(decimal);
        string.push_str(format!("{:.2}", decimals).trim_start_matches("0."));
    }
}

/// Gets the current locale's currency grouping separator
/// If a custom grouping separator is set,
/// the custom one will override the locale's
fn get_overriden_separator(env: &mut Environment, host: id) -> String {
    let cgs = env
        .objc
        .borrow::<NSNumberFormatterHostObject>(host)
        .currency_grouping_separator;
    if let Some(separator) = cgs {
        return ns_string::to_rust_string(env, separator).to_string();
    } else {
        // TODO: set default locale separator
        unimplemented!();
    }
}

#[cfg(test)]
mod ns_number_formatter_tests {
    use super::*;
    #[test]
    fn separator_tests() {
        // No separators
        let num_str_1 = format_number_with_separator(10.0, ',', 3);
        assert!(num_str_1 == "10");

        // No separators, but with exactly 3 digits
        let num_str_2 = format_number_with_separator(100.0, ',', 3);
        assert!(num_str_2 == "100");

        // One separator
        let num_str_3 = format_number_with_separator(1000.0, ',', 3);
        assert!(num_str_3 == "1,000");

        // Multiple separators
        let num_str_4 = format_number_with_separator(1000000.0, ',', 3);
        assert!(num_str_4 == "1,000,000");

        // Custom separator "."
        let num_str_5 = format_number_with_separator(10000.0, '.', 3);
        assert!(num_str_5 == "10.000");
    }

    #[test]
    fn decimal_tests() {
        // No decimals
        let mut dec_str_1 = String::from("1,000");
        append_decimal_if_exists(&mut dec_str_1, 1000.0, ".");
        assert!(dec_str_1 == "1,000");

        // Decimals
        let mut dec_str_2 = String::from("1,000");
        append_decimal_if_exists(&mut dec_str_2, 1000.21, ".");
        assert!(dec_str_2 == "1,000.21");

        // Decimals with custom decimal ","
        let mut dec_str_3 = String::from("1000");
        append_decimal_if_exists(&mut dec_str_3, 1000.21, ",");
        assert!(dec_str_3 == "1000,21");
    }
}
