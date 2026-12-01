//! XSD string pattern (regexp) validation via generated CalMessage types.

use rcal::uci::CalMessage;
use rcal::uci::types::*;

#[test]
fn global_element_string_pattern_checks() {
    let mut msg = SystemStatus_::cal_create();

    *msg.message_header_mut().schema_version_mut() = "002.5.0".to_string();
    *msg.message_header_mut().mode_mut() = MessageModeEnum::Simulation;

    *msg.security_information_mut().classification_mut() = ClassificationEnum::U;
    msg.security_information_mut().owner_producer_mut().push(
        OwnerProducerChoiceType_::GovernmentIdentifier {
            inner: OwnerProducerEnum::Usa,
        },
    );
    msg.security_information_mut()
        .classification_reason_set("TOP SECRET".to_string());

    *msg.message_data_mut().system_state_mut() = SystemStateEnum::Operational;
    *msg.message_data_mut().source_mut() = SystemSourceEnum::Actual;
    msg.message_data_mut().communications_enable();
    *msg.message_data_mut()
        .communications_mut()
        .unwrap()
        .mission_communications_state_mut() = MissionCommunicationsStateEnum::Active;

    msg.is_valid().unwrap();

    msg.security_information_mut()
        .classified_by_set("This is a test (authority)".to_string());
    msg.is_valid().unwrap();

    msg.message_data_mut().model_set("Foo".to_string());
    msg.is_valid().unwrap();

    msg.message_data_mut()
        .model_set("123456789012345678901234567890123".to_string());
    if !msg.is_valid().is_err() {
        panic!("Matched invalid regexp");
    }

    msg.message_data_mut().model_set("Foo\x7f".to_string());
    if !msg.is_valid().is_err() {
        panic!("Matched invalid regexp");
    }
}
