let
  domain = "ankiquest.rationality-munich.com";
in
  {
    paths,
    modulesPath,
    lib,
    inputs,
    ...
  }: {
    # The public AnkiQuest server: an EC2 instance, booted from
    # the official NixOS AMI.
    imports = [
      (modulesPath + "/virtualisation/amazon-image.nix")
      "${paths.roles}/base.nix"
      inputs.ankiquest.nixosModules.default
    ];

    # EC2 configures its interface over DHCP; NetworkManager would fight it,
    # and there is no hardware to need firmware for.
    networking.networkmanager.enable = lib.mkForce false;
    hardware.enableAllFirmware = lib.mkForce false;

    networking.firewall.allowedTCPPorts = [80 443];

    services = {
      ankiquest = {
        enable = true;
        inherit domain;
        registration = true;
        weekTimezone = "UTC";
        weekRolloverHour = 0;
      };
      # nginx logs visitor IPs. Keep a week, as the privacy notice says.
      logrotate.settings.nginx = {
        frequency = "daily";
        rotate = 6; # plus today's log: 7 days
      };
      nginx = {
        enable = true;
        recommendedTlsSettings = true;
        recommendedOptimisation = true;
        recommendedProxySettings = true;
        recommendedGzipSettings = true;
      };
    };

    security.acme = {
      acceptTerms = true;
      defaults.email = "contact@ankiquest.org";
    };

    system.stateVersion = "26.11";
  }
