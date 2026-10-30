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

    # Configured from this flake, not from instance user data.
    virtualisation.amazon-init.enable = false;

    networking.firewall.allowedTCPPorts = [80 443];

    services = {
      ankiquest = {
        enable = true;
        inherit domain;
        registration = true;
        ntfy = "https://ntfy.sh";
        streakMinutes = 10;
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
        # Ten requests a second per address, with room for a page and all its
        # profile pictures at once; past that nginx answers 429 before
        # AnkiQuest sees the request.
        appendHttpConfig = ''
          limit_req_zone $binary_remote_addr zone=ankiquest:10m rate=10r/s;
          limit_req_status 429;
        '';
        virtualHosts.${domain}.locations."/".extraConfig = "limit_req zone=ankiquest burst=100 nodelay;";
      };
    };

    security.acme = {
      acceptTerms = true;
      defaults.email = "contact@ankiquest.org";
    };

    system.stateVersion = "26.11";
  }
