use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub enum Field {
    SSCC,
    GTIN,
    GTINContent,
    Batch,
    ProductionDate,
    DueDate,
    PackagingDate,
    BestBeforeDate,
    SellByDate,
    ExpirationDate,
    ProductVariant,
    SerialNumber,
}

impl Field {
    fn from_str(s: &str) -> Option<Self> {
        match s {
            "00" => Some(Self::SSCC),
            "01" => Some(Self::GTIN),
            "02" => Some(Self::GTINContent),
            "10" => Some(Self::Batch),
            "11" => Some(Self::ProductionDate),
            "12" => Some(Self::DueDate),
            "13" => Some(Self::PackagingDate),
            "15" => Some(Self::BestBeforeDate),
            "16" => Some(Self::SellByDate),
            "17" => Some(Self::ExpirationDate),
            "20" => Some(Self::ProductVariant),
            "21" => Some(Self::SerialNumber),
            _ => None,
        }
    }

    fn get_type(&self) -> FieldLength {
        match self {
            Field::SSCC => FieldLength::Fixed(18),
            Field::GTIN => FieldLength::Fixed(14),
            Field::GTINContent => FieldLength::Fixed(14),
            Field::Batch => FieldLength::Variable,
            Field::ProductionDate => FieldLength::Fixed(6),
            Field::DueDate => FieldLength::Fixed(6),
            Field::PackagingDate => FieldLength::Fixed(6),
            Field::BestBeforeDate => FieldLength::Fixed(6),
            Field::SellByDate => FieldLength::Fixed(6),
            Field::ExpirationDate => FieldLength::Fixed(6),
            Field::ProductVariant => FieldLength::Fixed(2),
            Field::SerialNumber => FieldLength::Variable,
        }
    }
}

#[derive(Debug)]
enum FieldLength {
    Variable,
    Fixed(usize),
}

pub(crate) fn decode_gs1(data: &[u8]) -> Option<HashMap<Field, String>> {
    let data_string = String::from_utf8(data.to_vec()).unwrap();

    let mut offset = 0;
    let mut output: HashMap<Field, String> = HashMap::new();

    while offset < data_string.len() {
        let field = &data_string[offset..offset + 2];
        let field = Field::from_str(field);

        if let Some(field) = field {
            offset += 2;

            match field.get_type() {
                FieldLength::Fixed(n) => {
                    if let Some(data) = data_string.get(offset..offset + n) {
                        output.insert(field, data.to_string());
                    } else {
                        return None;
                    }
                    offset += n;
                }
                FieldLength::Variable => {
                    if let Some(remainder) = data_string.get(offset..) {
                        let n = if let Some(n) = remainder.find('\u{001D}') {
                            n
                        } else {
                            remainder.len()
                        };

                        if let Some(data) = remainder.get(..n) {
                            output.insert(field, data.to_string());
                        } else {
                            return None;
                        }

                        offset += n + 1; // Include termination char
                    } else {
                        return None;
                    }
                }
            }
        } else {
            return None;
        }
    }

    Some(output)
}
