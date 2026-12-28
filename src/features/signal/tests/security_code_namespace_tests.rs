use super::*;

#[test]
fn security_code_own_device_compares_phone_numbers_and_lids_in_their_own_namespace() {
    let own_pn = Jid::pn("15550001000");
    let own_lid = Jid::lid("100000000000001");
    let is_own = |j: &Jid| is_own_security_code_device(Some(&own_pn), Some(&own_lid), j);

    // Our own phone number and LID.
    assert!(is_own(&own_pn));
    assert!(is_own(&own_lid));
    assert!(is_own(&Jid::new("15550001000", Server::Hosted)));

    // Same digits in the other namespace belong to a peer.
    assert!(!is_own(&Jid::lid("15550001000")));
    assert!(!is_own(&Jid::pn("100000000000001")));
    assert!(!is_own_security_code_device(
        Some(&own_pn),
        None,
        &Jid::lid("15550001000")
    ));

    // A different device id of our own account is not this device.
    assert!(!is_own(&own_pn.with_device(7)));

    // Unrelated peers.
    assert!(!is_own(&Jid::lid("100000000000002")));
}

#[test]
fn security_code_peer_account_check_keeps_namespaces_apart() {
    let own_pn = Jid::pn("15550001000");
    let own_lid = Jid::lid("100000000000001");

    assert!(same_account_user(&own_lid, &own_lid.with_device(3)));
    assert!(same_account_user(&own_pn, &own_pn));
    // A peer whose LID has our phone number's digits is not our account.
    assert!(!same_account_user(&Jid::lid("15550001000"), &own_pn));
    assert!(!same_account_user(&Jid::pn("100000000000001"), &own_lid));
}

#[tokio::test]
async fn security_code_v3_succeeds_after_complete_refresh() {
    security_code_success(SecurityCodeVersion::V3).await;
}

#[tokio::test]
async fn security_code_v4_succeeds_after_complete_refresh() {
    security_code_success(SecurityCodeVersion::V4).await;
}
